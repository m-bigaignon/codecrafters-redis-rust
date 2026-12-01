use std::{
    io::{self, prelude::*},
    net::TcpListener,
    str::from_utf8,
};

const MESSAGE_SIZE: usize = 5;

fn main() -> io::Result<()> {
    println!("Logs from your program will appear here!");
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut read_bytes = [0u8; MESSAGE_SIZE];
                stream.read_exact(&mut read_bytes)?;
                let message = from_utf8(&read_bytes).expect("Valid utf8");
                println!("Buffer Received: {message}");
                // let buf_reader = BufReader::new(&stream);
                // buf_reader
                //     .lines()
                //     .map(|result| result.unwrap())
                //     .take_while(|line| !line.is_empty())
                //     .for_each(|line| println!("{line}"));
                let response = "+PONG\r\n";
                stream.write_all(response.as_bytes()).unwrap();
            }
            Err(e) => {
                println!("Error: {}", e)
            }
        }
    }
    Ok(())
}
