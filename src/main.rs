#![allow(unused_imports)]
use std::{
    io::{self, BufReader, prelude::*},
    net::{TcpListener, TcpStream},
};

fn main() -> io::Result<()> {
    println!("Logs from your program will appear here!");
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let response = "+PONG\r\n";
                stream.write_all(response.as_bytes()).unwrap();
            }
            Err(e) => {
                println!("Error: {}", e)
            }
        }
        // let buf_reader = BufReader::new(&stream);
        // buf_reader
        //     .lines()
        //     .map(|result| result.unwrap())
        //     .take_while(|line| !line.is_empty())
        //     .for_each(|line| println!("{line}"));
    }
    Ok(())
}
