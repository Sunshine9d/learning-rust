use std::sync::Arc;
use anyhow::Result;
use tokio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
mod command;
use command::Command;
mod store;
mod persistence;

use store::KeyValueStore;

async fn handle_client(socket: tokio::net::TcpStream, store: Arc<KeyValueStore>) -> anyhow::Result<()> {
    // This function would handle the client connection.
    // You can implement your logic here.
    println!("Handling client connection: {:?}", socket.peer_addr());
    let (reader, mut writer) = socket.into_split();
    let mut reader = tokio::io::BufReader::new(reader);
    let mut line = String::new();
    loop {
        line.clear();
        let bytes_read =  reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            // EOF reached, client has closed the connection
            println!("Client disconnected");
            break;
        }
        println!("Received: {}", line.trim());
        let command = Command::parse(&line);
        match command {
            Command::Get(key) => {
                println!("Get command received for key: {}", key);
                // Here you would normally retrieve the value for the key
                let value = store.get(&key);
                writer.write_all(format!("Value for {}: {}\n",key, value.unwrap()).as_bytes()).await?;
            }
            Command::Set(key, value) => {
                println!("Set command received for key: {}, value: {}", key, value);
                // Here you would normally set the value for the key
                store.set(key.clone(), value.clone());
                writer.write_all(format!("Set {} to {}\n", key, value).as_bytes()).await?;
            }
            Command::Delete(key) => {
                println!("Delete command received for key: {}", key);
                // Here you would normally delete the key
                store.delete(&key);
                writer.write_all(format!("Deleted {}\n", key).as_bytes()).await?;
            }
            Command::Unknown => {
                println!("Unknown command received: {}", line.trim());
                writer.write_all(b"Unknown command\n").await?;
            }
            Command::List => {
                println!("List command received");
                // Here you would normally list all keys

                let value = store.list();
                if value.is_empty() {
                    writer.write_all(b"No keys found\n").await?;
                } else {
                    let response = format!("Keys: {}\n", value.join(", "));
                    writer.write_all(response.as_bytes()).await?;
                }
            }
            Command::Exit => {
                println!("Exit command received, closing connection");
                writer.write_all(b"Goodbye!\n").await?;
                break; // Exit the loop to close the connection
            }
        }

    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;
    println!("listening on port 7878");
    
    let store = Arc::new(KeyValueStore::new());
    store.load("store.json").await?;
    loop {
        let (socket, addr) = listener.accept().await?;
        println!("Accepted connection from: {}", addr);
        // Clone the Arc to share the store with the client handler
        let store_clone = store.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, store_clone).await {
                // store_clone.save("store.json").await.unwrap();
                eprintln!("Error handling client: {}", e);
            }
        });
        
    }
    
}
