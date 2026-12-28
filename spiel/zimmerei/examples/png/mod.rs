//! For the examples that paint: a picture as a file.

/// An uncompressed PNG. Nothing here is worth a library.
pub fn png(b: usize, h: usize, punkte: &[u8]) -> Vec<u8> {
    let crc = |d: &[u8]| !d.iter().fold(!0u32, |c, x| (0..8).fold(c ^ *x as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }));
    let mut aus = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut stueck = |art: &[u8], daten: &[u8]| {
        aus.extend((daten.len() as u32).to_be_bytes());
        let voll = [art, daten].concat();
        aus.extend(&voll);
        aus.extend(crc(&voll).to_be_bytes());
    };
    stueck(b"IHDR", &[&(b as u32).to_be_bytes()[..], &(h as u32).to_be_bytes(), &[8, 6, 0, 0, 0]].concat());
    let roh: Vec<u8> = punkte.chunks(b * 4).flat_map(|z| [&[0], z].concat()).collect();
    let (mut s, mut t) = (1u32, 0u32);
    roh.iter().for_each(|x| {
        s = (s + *x as u32) % 65521;
        t = (t + s) % 65521;
    });
    let mut z = vec![0x78, 1];
    let n = roh.chunks(65535).count();
    for (i, c) in roh.chunks(65535).enumerate() {
        z.push((i + 1 == n) as u8);
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend(c);
    }
    z.extend((t << 16 | s).to_be_bytes());
    stueck(b"IDAT", &z);
    stueck(b"IEND", &[]);
    aus
}
