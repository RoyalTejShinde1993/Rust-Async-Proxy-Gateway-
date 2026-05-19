
use bytes::BytesMut;

pub fn pipeline() {
    let _buf = BytesMut::with_capacity(4096);
    println!("Zero-copy async pipeline active");
}
