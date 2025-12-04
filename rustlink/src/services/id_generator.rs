use nanoid::nanoid;

const ALPHABET: [char; 62] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm',
    'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M',
    'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

pub fn generate_short_code(length: usize) -> String {
    nanoid!(length, &ALPHABET)
}

pub fn validate_custom_alias(alias: &str) -> Result<(), String> {
    if alias.len() < 3 || alias.len() > 20 {
        return Err("Alias must be between 3 and 20 characters".to_string());
    }

    if !alias.chars().all(|c| ALPHABET.contains(&c)) {
        return Err("Alias can only contain alphanumeric characters".to_string());
    }

    Ok(())
}