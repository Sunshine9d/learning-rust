pub fn run() {
    let handled = std::thread::spawn(|| {
        for i in 1..5 {
            println!("Thread: {}", i);
        }
    });
    for i in 1..5 {
        println!("Main thread: {}", i);
    }
    handled.join().unwrap();
    // let v = vec![1, 2, 3];
    // let handle = std::thread::spawn(move || {
    //     println!("Vector: {:?}", v);
    // });
    // handle.join().unwrap();
    // let hanled = std::thread::spawn(|| {
    //     panic!("this shouldn't happen");
    // });
    // let result = hanled.join();
    // match result {
    //     Ok(_) => println!("Thread completed successfully"),
    //     Err(e) => println!("Thread panicked: {:?}", e),
    // }

    //chanel
    // let (tx, rx) = std::sync::mpsc::channel();
    // // tx.send(String::from("Hello, World!")).unwrap();
    // // let received = rx.recv().unwrap();
    // std::thread::spawn(move || {
    //     let messages = vec!["Hello", "from", "the", "thread"];
    //     for message in messages {
    //         tx.send(message).unwrap();
    //         std::thread::sleep(std::time::Duration::from_secs(1));
    //     }
    // }).join().unwrap();
    // let received = rx.recv().unwrap();
    // let received = rx.try_recv().unwrap();
    // println!("Received {}", received);
    let (tx, rx) = std::sync::mpsc::channel();
    for i in 1..5 {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let message = format!("Message {}", i);
            tx.send(message).unwrap();
        });
    }
    drop(tx); // Close the channel
    for received in rx {
        println!("Received: {}", received);
    }
}