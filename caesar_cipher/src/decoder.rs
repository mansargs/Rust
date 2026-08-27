pub fn decoder(input : &str, shift : u8) -> String {
    input
        .bytes()
        .map(|b| {
            if b.is_ascii_lowercase() {
                let pos = b - b'a';
                let decoded = (pos as i16 - shift as i16).rem_euclid(26);
                (decoded as u8 + b'a') as char
            } else if b.is_ascii_uppercase() {
                let pos = b - b'A';
                let decoded = (pos as i16 - shift as i16).rem_euclid(26);
                (decoded as u8 + b'A') as char
            } else {
                b as char
            }
        }).collect()
}