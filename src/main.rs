use std::{
    io::{self, BufReader, LineWriter, prelude::*},
    net::{TcpListener, TcpStream},
    str::from_utf8,
};

const MESSAGE_SIZE: usize = 512;

struct Codec {
    reader: BufReader<TcpStream>,
    writer: LineWriter<TcpStream>,
}

impl Codec {
    pub fn new(stream: TcpStream) -> io::Result<Self> {
        let reader = BufReader::new(stream.try_clone()?);
        let writer = LineWriter::new(stream);
        Ok(Self { reader, writer })
    }
}

fn main() -> io::Result<()> {
    println!("Logs from your program will appear here!");
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                loop {
                    let mut buffer = [0u8; MESSAGE_SIZE];
                    let bytes_read = stream.read(&mut buffer)?;
                    let message = from_utf8(&buffer).expect("Valid utf8");
                    println!("Buffer Received: {message}");
                    // buf_reader
                    //     .lines()
                    //     .map(|result| result.unwrap())
                    //     .take_while(|line| !line.is_empty())
                    //     .for_each(|line| println!("{line}"));
                    let response = "+PONG\r\n";
                    stream.write_all(response.as_bytes()).unwrap();
                }
            }
            Err(e) => {
                println!("Error: {}", e)
            }
        }
    }
    Ok(())
}
