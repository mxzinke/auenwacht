/// Ohne I, O, 0 und 1, damit sich der Code gut vorlesen lässt. 32 Zeichen, also
/// verteilt `byte % 32` gleichmäßig.
const CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const CODE_LENGTH: usize = 6;

/// Zufälliger Sitzungsschlüssel mit 128 Bit.
pub fn new_key() -> Result<String, String> {
    Ok(random::<16>()?.iter().map(|b| format!("{b:02x}")).collect())
}

/// Kurzer Beitrittscode zum Vorlesen oder Abtippen.
pub fn new_code() -> Result<String, String> {
    Ok(random::<CODE_LENGTH>()?
        .iter()
        .map(|b| char::from(CODE_ALPHABET[usize::from(b % 32)]))
        .collect())
}

/// ICE-Zugang für den Link: `ufrag` mit 8 und `pwd` mit 24 Zeichen, also 120
/// Bit. Der Browser zeigt `pwd` nie im Netz, er signiert damit nur.
pub fn new_ice() -> Result<(String, String), String> {
    let text = |bytes: &[u8]| -> String {
        bytes
            .iter()
            .map(|b| char::from(ICE_ALPHABET[usize::from(b % 32)]))
            .collect()
    };
    Ok((text(&random::<8>()?), text(&random::<24>()?)))
}

/// Klein geschrieben, damit niemand den Link mit der Losung verwechselt.
const ICE_ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";

/// Vergleicht ohne früh abzubrechen, damit die Dauer nichts verrät.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// Gleicht Eingaben wie `abc-def` oder `ABC DEF` an die erzeugte Form an.
pub fn normalize_code(input: &str) -> String {
    input
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)
        .map_err(|_| "Der Herold findet keine sichere Losung.".to_owned())?;
    Ok(bytes)
}
