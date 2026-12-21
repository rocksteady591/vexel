use crate::tx::Tx;
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};


fn key(id: u8) -> Result<Ed25519KeyPair, String> {
    if !(1..3).contains(&id) {
        return Err("нужен номер 1, 2 или 3".into());
    }

    let seed = [id;32];
    Ed25519KeyPair::from_seed_unchecked(&seed).map_err(|_| "не удалось создать учебный ключ".into())
}

pub fn address(id: u8) -> Result<[u8;32], String> {
    let pair = key(id)?;
    pair.public_key().as_ref().try_into().map_err(|_| "открытый ключ должен занимать 32 байта".into())
}

pub fn sign(id: &u8, to: [u8;32], amount: u64, nonce: u64) -> Result<Tx, String> {
    
}