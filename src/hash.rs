use sha2::{Digest, Sha256};

pub fn digest(data: &[u8]) -> [u8;32] {
    let result = Sha256::digest(&data);
    result.into()
}

pub fn hex(data: &[u8]) -> String {
    let mut result = String::new();
    for byte in data {
        result.push_str(&format!("{byte:02x}"));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_answer() {
        let value = digest(b"abc");
        println!("SHA-256(abc) = {}", hex(&value));
        assert_eq!(
            hex(&value),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(hex(&[0, 10, 255]), "000aff");
    }

    #[test]
    fn even_a_space_matters() {
        assert_eq!(digest(b"abc"), digest(b"abc"));
        assert_ne!(digest(b"abc"), digest(b"abc "));
    }
}