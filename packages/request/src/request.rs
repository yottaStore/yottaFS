use minicbor::{CborLen, Decode, Encode};
use serde::{Deserialize, Serialize};

#[derive(Encode, Decode, CborLen)]
#[cbor(transparent)]
struct W3 {
    #[n(0)]
    inner: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize, Encode, Decode, CborLen)]
pub enum RequestType {
    #[n(0)]
    Read,
    #[n(1)]
    Write,
}

#[derive(Debug, Serialize, Deserialize, Encode, Decode, CborLen)]
pub struct Request {
    #[b(0)]
    pub record: String,
    #[n(1)]
    pub req_type: RequestType,
    #[n(2)]
    pub payload: Vec<u8>,
}

impl Request {
    pub fn new() -> Self {
        Self {
            record: "hello".to_string(),
            req_type: RequestType::Read,
            payload: vec![],
        }
    }
}
