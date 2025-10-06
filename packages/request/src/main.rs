use minicbor::decode;
use minicbor_ser::{from_slice, to_vec};
use request::request;

fn main() {
    let r = request::Request::new();
    let buff = to_vec(&r).unwrap();
    let from_r: request::Request = from_slice(&buff).unwrap();

    println!("Original: {:?}", r);
    println!("Hydrated: {:?}", from_r);
    println!("Buffer: {:?}", buff);

    let input = ["hello", "world"];
    let mut buffer = [0u8; 128];

    minicbor::encode(&input, buffer.as_mut()).unwrap();
    let output: [&str; 2] = decode(buffer.as_ref()).unwrap();

    println!("Original: {:?}", input);
    println!("Hydrated: {:?}", output);
    println!("Buffer: {:?}", buffer);

    minicbor::encode(&r, buffer.as_mut()).unwrap();
}
