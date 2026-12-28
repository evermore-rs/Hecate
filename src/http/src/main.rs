// main.rs

use std::{io::{Read, Write}, net::{TcpListener, TcpStream}};

use http::prelude::*;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    for socket in listener.incoming() {
        let mut socket = match socket {
            Ok(socket) => socket,
            Err(e) => {
                eprintln!("Failed to accept connection: {e}");
                continue;
            }
        };

        let mut buf = [0; 1048];
        let length = socket.read(&mut buf)?;

        let message = Vec::from(&buf[..length]);
        let request = Request::parse_request(&message);
        println!("{}", request.unwrap());

        break;
    }

    Ok(())
}

// HTTP-message = start-line CRLF
//                *( field-line CRLF )
//                CRLF
//                [ message-body ]

