pub fn encoder(input : &str, shift : u8) -> String {
    input
        .bytes()
        .map(|b| {
            if b.is_ascii_lowercase() {
                ((b - b'a' + shift) % 26 + b'a') as char
            } else if b.is_ascii_uppercase() {
                ((b - b'A' + shift) % 26 + b'A') as char
            } else {
                b as char
            }
        }).collect()
}