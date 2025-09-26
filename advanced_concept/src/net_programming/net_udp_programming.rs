use std::net::UdpSocket;
pub fn run() -> std::io::Result<()> {
    // using UDP sockets for communication
    let socket= UdpSocket::bind("127.0.0.1:7878");
    let socket = match socket {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to bind socket: {}", e);
            return Err(e);
        }
    };
    println!("Listening on: {}", socket.local_addr().unwrap());
    let mut buffer = [0; 1024];
    loop {
        match socket.recv_from(&mut buffer) {
            Ok((size, src)) => {
                println!("Received {} bytes from {}", size, src);
                let received_data = &buffer[..size];
                println!("Content: {}", String::from_utf8_lossy(received_data));
                
                // Echo back the received data
                if let Err(e) = socket.send_to(received_data, src) {
                    eprintln!("Failed to send data back: {}", e);
                } else {
                    println!("Data echoed back to {}", src);
                }
            }
            Err(e) => {
                eprintln!("Failed to receive data: {}", e);
            }
        }
    }
    
}