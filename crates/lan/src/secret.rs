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
        .map_err(|e| format!("Das System liefert keine Zufallszahlen: {e}"))?;
    Ok(bytes)
}
