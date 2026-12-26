use sha2::{Sha256, Digest};
use std::io::Read;
use std::fs::File;
use std::time::Instant;
fn main(){
    let path=std::env::args().nth(1).expect("invented file required");
    let start=Instant::now();
    let mut f=File::open(path).unwrap();
    let mut b=vec![0u8;1024*1024];
    let mut nbytes=0usize;let mut h=Sha256::new();
    loop {let n=f.read(&mut b).unwrap();if n==0{break}nbytes+=n;h.update(&b[..n]);}
    let digest=format!("{:x}",h.finalize());let ns=start.elapsed().as_nanos();
    println!("{digest} {nbytes} {ns}");
}
