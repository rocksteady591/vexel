use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tx {
    from: [u8; 32],
    to: [u8; 32],
    amount: u64,
    nonce: u64,
    signature: Vec<u8>,
}
