use std::sync::{Mutex, Arc};
pub fn run() {
    // Implement a Simple Thread in Rust
    let handled = std::thread::spawn(|| {
        println!("Hello from the spawned thread!");
    });
    println!("Hello from the main thread!");
    handled.join().unwrap();

    // Send a Message Between Threads Using Channels
    let (tx, rx) = std::sync::mpsc::channel();
    let handled = std::thread::spawn(move || {
        tx.send(String::from("Hello, world!")).unwrap();
    });
    let received = rx.recv().unwrap();
    println!("Received: {}", received);
    handled.join().unwrap();

    // Lock a Mutex to Increment a Shared Counter
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        let handle = std::thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
            
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    println!("Result: {}", *counter.lock().unwrap());

    // Transfer Ownership of a Vector to a New Thread
    let v = vec![1, 2, 3];
    let handle = std::thread::spawn(move || {
        println!("Here's a vector: {:?}", v);
    });
    handle.join().unwrap();
    // Clone a Sender for Multiple Producers
    let (tx, rx) = std::sync::mpsc::channel();
    for i in 1..6 {
        let tx_clone = tx.clone();
        std::thread::spawn(move || {
            tx_clone.send(i).unwrap();
        });
    }
    drop(tx); // Close the channel
    for received in rx.iter().take(5) {
        println!("Received: {}", received);
    }

    // 8 Implement a Simple Mutex Locking Mechanism
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = std::thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("Result: {}", *counter.lock().unwrap());
}
