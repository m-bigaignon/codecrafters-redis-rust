use std::{
    io::{self, BufReader, LineWriter, prelude::*},
    net::{TcpListener, TcpStream},
    str::from_utf8,
};

use threadpool::ThreadPool;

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

fn handle_connection(mut codec: Codec) {
    loop {
        let mut buffer = [0u8; MESSAGE_SIZE];
        let _ = codec.reader.read(&mut buffer).unwrap();
        let message = from_utf8(&buffer).expect("Valid utf8");
        println!("Received: {message}");
        codec.writer.write_all("+PONG\r\n".as_bytes()).unwrap();
    }
}

fn main() -> io::Result<()> {
    println!("Logs from your program will appear here!");
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let pool = ThreadPool::new(4);
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let codec = Codec::new(stream).unwrap();
                pool.execute(|| handle_connection(codec));
            }
            Err(e) => {
                println!("Error: {}", e)
            }
        }
    }
    Ok(())
}
