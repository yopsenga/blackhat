use std::env::args;
use std::fs::File;
use std::io::{BufRead, BufReader};
mod error;
mod subdomain;
fn main() -> Result<(), anyhow::Error> {
    let args: Vec<_> = args().collect();

    if args.len() > 1 {
        for arg in args {
            println!("les arguments sont : {}", arg);
        }
    } else {
        return Err("tu n'as pas donné d'argument");
    }

    let file = File::open("wordlist.txt")?;
    let buf = BufReader::new(file);

    for line in buf.lines() {
        println!("{:?}", &line);
    }

    Ok(())
}
