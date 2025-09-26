use std::net::UdpSocket;
use std::io::{self};
pub fn run() -> std::io::Result<()> {
    // create a client that sends a message to a server using UDP
    let socket = UdpSocket::bind("0.0.0.0:8888");
    let socket = match socket {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to bind socket: {}", e);
            return Err(e);
        }
    };
    let server_addr = "127.0.0.1:7878";
    println!("Client is running. Type a message to send to the server at {}:", server_addr);

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        if input.is_empty() {
            continue; // Skip empty messages
        }

        // Send the message to the server
        match socket.send_to(input.as_bytes(), server_addr) {
            Ok(size) => println!("Sent {} bytes to {}", size, server_addr),
            Err(e) => eprintln!("Failed to send data: {}", e),
        }

        // Optionally, wait for a response from the server
        let mut buffer = [0; 1024];
        match socket.recv_from(&mut buffer) {
            Ok((size, src)) => {
                let received_data = &buffer[..size];
                println!("Received {} bytes from {}: {}", size, src, String::from_utf8_lossy(received_data));
            }
            Err(e) => eprintln!("Failed to receive data: {}", e),
        }
    }
}