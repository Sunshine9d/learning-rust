use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
// This module is for net programming tasks.

// function to handle incoming TCP connections
fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 5];
    let mut all_data = Vec::new();

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                // Connection closed
                println!("Connection closed by client.");
                break;
            }
            Ok(size) => {
                all_data.extend_from_slice(&buffer[..size]);
                println!("Received {} bytes chunk", size);
            }
            Err(e) => {
                eprintln!("Failed to read from stream: {}", e);
                break;
            }
        }
    }

    if !all_data.is_empty() {
        println!("Total received: {} bytes", all_data.len());
        println!("Content: {}", String::from_utf8_lossy(&all_data));
    }
    // Echo back the received data
    if let Err(e) = stream.write_all(&all_data) {
        eprintln!("Failed to write to stream: {}", e);
    } else {
        println!("Data echoed back to client.");
    }
}
pub fn run1() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    // (echo "test.txt" && cat test.txt) | nc 127.0.0.1 7878
    println!("Listening on: {}", listener.local_addr().unwrap());
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New connection: {}", stream.peer_addr().unwrap());
                handle_client(stream);
            }
            Err(e) => {
                eprintln!("Failed to accept connection: {}", e);
            }
        }
    }
}