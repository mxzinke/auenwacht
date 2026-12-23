//! Pure Rust crypto for the data channel. The DTLS glue follows
//! str0m-rust-crypto 0.7 (MIT OR Apache-2.0). That crate also generates
//! certificates with rcgen, which pulls aws-lc into dimpl 0.9, so the room
//! certificate is written here. A data channel carries no media, so the SRTP
//! ciphers exist only to satisfy the interface and refuse every packet.

use std::sync::{Arc, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use aes::cipher::BlockCipherEncrypt;
use hmac::{Hmac, KeyInit, Mac};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::EncodePrivateKey;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use str0m::crypto::dtls::{
    DtlsCert, DtlsImplError, DtlsInstance, DtlsOutput, DtlsProvider, DtlsVersion, ProtocolVersion,
};
use str0m::crypto::{
    AeadAes128GcmCipher, AeadAes256GcmCipher, Aes128CmSha1_80Cipher, CryptoError, CryptoProvider,
    Sha1HmacProvider, Sha1Provider, Sha256Provider, SrtpProvider, SupportedAeadAes128Gcm,
    SupportedAeadAes256Gcm, SupportedAes128CmSha1_80,
};

/// The provider every connection of the room shares.
pub fn provider() -> Arc<CryptoProvider> {
    static PROVIDER: OnceLock<Arc<CryptoProvider>> = OnceLock::new();
    PROVIDER
        .get_or_init(|| {
            Arc::new(CryptoProvider {
                srtp_provider: &NoMedia,
                sha1_hmac_provider: &Hashes,
                sha1_provider: &Hashes,
                sha256_provider: &Hashes,
                dtls_provider: &Dimpl,
            })
        })
        .clone()
}

/// HMAC-SHA1 as STUN uses it.
pub fn sha1_hmac(key: &[u8], payloads: &[&[u8]]) -> [u8; 20] {
    let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC takes keys of any length");
    for payload in payloads {
        mac.update(payload);
    }
    mac.finalize().into_bytes().into()
}

#[derive(Debug)]
struct Hashes;

impl Sha1HmacProvider for Hashes {
    fn sha1_hmac(&self, key: &[u8], payloads: &[&[u8]]) -> [u8; 20] {
        sha1_hmac(key, payloads)
    }
}

impl Sha1Provider for Hashes {
    fn sha1(&self, data: &[u8]) -> [u8; 20] {
        Sha1::digest(data).into()
    }
}

impl Sha256Provider for Hashes {
    fn sha256(&self, data: &[u8]) -> [u8; 32] {
        Sha256::digest(data).into()
    }
}

#[derive(Debug)]
struct Dimpl;

impl DtlsProvider for Dimpl {
    /// The room brings its own certificate, so nothing is generated here.
    fn generate_certificate(&self) -> Option<DtlsCert> {
        None
    }

    fn new_dtls(
        &self,
        cert: &DtlsCert,
        now: Instant,
        version: DtlsVersion,
        mtu: Option<usize>,
    ) -> Result<Box<dyn DtlsInstance>, CryptoError> {
        // ICE has already proven the return path, so a server cookie adds nothing.
        let mut builder = dimpl::Config::builder().use_server_cookie(false);
        if let Some(mtu) = mtu {
            builder = builder.mtu(mtu);
        }
        let config = Arc::new(
            builder
                .build()
                .map_err(|e| CryptoError::Other(format!("dimpl: {e}")))?,
        );
        let cert = dimpl::DtlsCertificate {
            certificate: cert.certificate.clone(),
            private_key: cert.private_key.clone(),
        };
        let dtls = match version {
            DtlsVersion::Dtls12 => dimpl::Dtls::new_12(config, cert, now),
            DtlsVersion::Dtls13 => dimpl::Dtls::new_13(config, cert, now),
            _ => dimpl::Dtls::new_auto(config, cert, now),
        };
        Ok(Box::new(Session(dtls)))
    }
}

struct Session(dimpl::Dtls);

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session")
    }
}

impl DtlsInstance for Session {
    fn set_active(&mut self, active: bool) {
        self.0.set_active(active);
    }
    fn handle_packet(&mut self, packet: &[u8]) -> Result<(), DtlsImplError> {
        self.0.handle_packet(packet)
    }
    fn poll_output<'a>(&mut self, buf: &'a mut [u8]) -> DtlsOutput<'a> {
        self.0.poll_output(buf)
    }
    fn handle_timeout(&mut self, now: Instant) -> Result<(), DtlsImplError> {
        self.0.handle_timeout(now)
    }
    fn send_application_data(&mut self, data: &[u8]) -> Result<usize, DtlsImplError> {
        self.0.send_application_data(data)
    }
    fn is_active(&self) -> bool {
        self.0.is_active()
    }
    fn protocol_version(&self) -> Option<ProtocolVersion> {
        self.0.protocol_version()
    }
    fn is_closing(&self) -> bool {
        self.0.is_closing()
    }
    fn is_closed(&self) -> bool {
        self.0.is_closed()
    }
    fn close(&mut self) -> Result<(), DtlsImplError> {
        self.0.close()
    }
}

/// Media never flows here. Keys are still derived after the handshake.
#[derive(Debug)]
struct NoMedia;

fn no_media() -> Result<(), CryptoError> {
    Err(CryptoError::Other("Kein Bild und kein Ton".into()))
}

impl Aes128CmSha1_80Cipher for NoMedia {
    fn encrypt(&mut self, _: &[u8; 16], _: &[u8], _: &mut [u8]) -> Result<(), CryptoError> {
        no_media()
    }
    fn decrypt(&mut self, _: &[u8; 16], _: &[u8], _: &mut [u8]) -> Result<(), CryptoError> {
        no_media()
    }
}

impl AeadAes128GcmCipher for NoMedia {
    fn encrypt(
        &mut self,
        _: &[u8; 12],
        _: &[u8],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<(), CryptoError> {
        no_media()
    }
    fn decrypt(
        &mut self,
        _: &[u8; 12],
        _: &[&[u8]],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<usize, CryptoError> {
        no_media().map(|()| 0)
    }
}

impl AeadAes256GcmCipher for NoMedia {
    fn encrypt(
        &mut self,
        _: &[u8; 12],
        _: &[u8],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<(), CryptoError> {
        no_media()
    }
    fn decrypt(
        &mut self,
        _: &[u8; 12],
        _: &[&[u8]],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<usize, CryptoError> {
        no_media().map(|()| 0)
    }
}

impl SupportedAes128CmSha1_80 for NoMedia {
    fn create_cipher(&self, _: [u8; 16], _: bool) -> Box<dyn Aes128CmSha1_80Cipher> {
        Box::new(NoMedia)
    }
}

impl SupportedAeadAes128Gcm for NoMedia {
    fn create_cipher(&self, _: [u8; 16], _: bool) -> Box<dyn AeadAes128GcmCipher> {
        Box::new(NoMedia)
    }
}

impl SupportedAeadAes256Gcm for NoMedia {
    fn create_cipher(&self, _: [u8; 32], _: bool) -> Box<dyn AeadAes256GcmCipher> {
        Box::new(NoMedia)
    }
}

impl SrtpProvider for NoMedia {
    fn aes_128_cm_sha1_80(&self) -> &'static dyn SupportedAes128CmSha1_80 {
        &NoMedia
    }
    fn aead_aes_128_gcm(&self) -> &'static dyn SupportedAeadAes128Gcm {
        &NoMedia
    }
    fn aead_aes_256_gcm(&self) -> &'static dyn SupportedAeadAes256Gcm {
        &NoMedia
    }
    // Key derivation runs once per connection, so it stays correct.
    fn srtp_aes_128_ecb_round(&self, key: &[u8], input: &[u8], output: &mut [u8]) {
        if let Ok(cipher) = aes::Aes128::new_from_slice(key) {
            ecb(&cipher, input, output);
        }
    }
    fn srtp_aes_256_ecb_round(&self, key: &[u8], input: &[u8], output: &mut [u8]) {
        if let Ok(cipher) = aes::Aes256::new_from_slice(key) {
            ecb(&cipher, input, output);
        }
    }
}

fn ecb<C: BlockCipherEncrypt<BlockSize = aes::cipher::consts::U16>>(
    cipher: &C,
    input: &[u8],
    output: &mut [u8],
) {
    let (blocks, _) = input.as_chunks::<16>();
    let (outs, _) = output.as_chunks_mut::<16>();
    for (from, to) in blocks.iter().zip(outs) {
        let mut block = aes::Block::from(*from);
        cipher.encrypt_block(&mut block);
        to.copy_from_slice(&block);
    }
}

/// A self-signed ECDSA P-256 certificate for the room and its SHA-256
/// fingerprint. Browsers check nothing but that fingerprint.
pub fn certificate() -> Result<(DtlsCert, [u8; 32]), String> {
    let failed = || "Der Herold findet kein Siegel.".to_owned();
    let key = (0..8)
        .find_map(|_| {
            let mut bytes = [0; 32];
            getrandom::fill(&mut bytes).ok()?;
            SigningKey::from_slice(&bytes).ok()
        })
        .ok_or_else(failed)?;
    let mut serial = [0; 16];
    getrandom::fill(&mut serial).map_err(|_| failed())?;
    // Positive and without a leading zero byte.
    serial[0] = (serial[0] & 0x3f) | 0x40;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let name = der(
        0x30,
        &der(
            0x31,
            &der(0x30, &[OID_COMMON_NAME, &der(0x0c, b"Auenwacht")].concat()),
        ),
    );
    let point = key.verifying_key().to_sec1_point(false);
    let public = der(
        0x30,
        &[
            der(0x30, &[OID_EC_PUBLIC_KEY, OID_P256].concat()),
            der(0x03, &[&[0][..], point.as_bytes()].concat()),
        ]
        .concat(),
    );
    let validity = der(
        0x30,
        &[
            der(0x17, utc_time(now.saturating_sub(86_400)).as_bytes()),
            der(0x17, utc_time(now + 400 * 86_400).as_bytes()),
        ]
        .concat(),
    );
    let tbs = der(
        0x30,
        &[
            &[0xa0, 0x03, 0x02, 0x01, 0x02][..],
            &der(0x02, &serial),
            &der(0x30, OID_ECDSA_SHA256),
            &name,
            &validity,
            &name,
            &public,
        ]
        .concat(),
    );
    let signature: Signature = key.sign(&tbs);
    let certificate = der(
        0x30,
        &[
            tbs,
            der(0x30, OID_ECDSA_SHA256),
            der(0x03, &[&[0][..], signature.to_der().as_bytes()].concat()),
        ]
        .concat(),
    );
    let private_key = key
        .to_pkcs8_der()
        .map_err(|_| failed())?
        .as_bytes()
        .to_vec();
    let fingerprint = Sha256::digest(&certificate).into();
    Ok((
        DtlsCert {
            certificate,
            private_key,
        },
        fingerprint,
    ))
}

const OID_COMMON_NAME: &[u8] = &[0x06, 0x03, 0x55, 0x04, 0x03];
const OID_EC_PUBLIC_KEY: &[u8] = &[0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01];
const OID_P256: &[u8] = &[0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];
const OID_ECDSA_SHA256: &[u8] = &[0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02];

/// One DER element. Certificates here stay far below 64 KiB.
fn der(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    match body.len() {
        n @ 0..0x80 => out.push(n as u8),
        n @ 0x80..0x100 => out.extend([0x81, n as u8]),
        n => out.extend([0x82, (n >> 8) as u8, n as u8]),
    }
    out.extend_from_slice(body);
    out
}

/// `YYMMDDHHMMSSZ` for a Unix time, valid until 2049.
fn utc_time(seconds: u64) -> String {
    let days = seconds / 86_400;
    let rest = seconds % 86_400;
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{:02}{month:02}{day:02}{:02}{:02}{:02}Z",
        year % 100,
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_written_like_x509_wants() {
        assert_eq!(utc_time(0), "700101000000Z");
        assert_eq!(utc_time(951_782_400), "000229000000Z");
        assert_eq!(utc_time(1_798_675_199), "261230235959Z");
    }

    #[test]
    fn each_room_has_its_own_seal() {
        let (a, print) = certificate().unwrap();
        let (b, _) = certificate().unwrap();
        assert_ne!(a.certificate, b.certificate);
        assert_eq!(print, <[u8; 32]>::from(Sha256::digest(&a.certificate)));
        assert_eq!(a.certificate[0], 0x30);
    }
}
