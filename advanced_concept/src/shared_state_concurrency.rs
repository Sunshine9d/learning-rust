use num_cpus;

fn deep_recursion_or_large_arrays() {
    // Function that uses a lot of stack space
    let large_array = [0; 4_000_000]; // ~8MB on stack
    println!("Successfully allocated large array: {} bytes",
             std::mem::size_of_val(&large_array));
}
pub fn run() {
    // Get the number of logical cores (threads)
    let num_threads = num_cpus::get();
    println!("Number of logical CPU cores (threads): {}", num_threads);
    // Get the number of physical cores
    let num_physical_cores = num_cpus::get_physical();
    println!("Number of physical CPU cores: {}", num_physical_cores);
    // let data = 5;
    // let handle: Vec<_> =  (0..5).map(|_| {
    //     let data = data;
    //     std::thread::spawn(move || {
    //         println!("Thread data: {}", data);
    //     })
    // }).collect();
    // for h in handle {
    //     h.join().unwrap();
    // }
    // manual memory management clone for all
    // let mut data: Vec<i32> = (0..5).collect();
    // let mut i = 0;
    // let handles: Vec<_> =  (0..5).map(|x| {
    //     let mut data = data.clone();
    //     i += 1;
    //     std::thread::spawn(move || {
    //         data.push(i);
    //         println!("Thread data: {:?}", data);
    //     })
    // }).collect();
    // for h in handles {
    //     h.join().unwrap();
    // }

    // using Arc and Mutex
    use std::sync::{Arc, Mutex};
    use std::thread;
    let num_threads = thread::available_parallelism().unwrap().get();
    println!("Number of threads: {}", num_threads);
    let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    let mut i = 0;
    let handles: Vec<_>= (0..5).map(|_| {
        let data = Arc::clone(&data);
        i += 1;
        thread::spawn(move || {
            let mut data = data.lock().unwrap();
            // if i == 2 {
            //     panic!("Thread panicked");
            // }
            data.push(i);
            println!("Thread data: {:?}", *data);
        })
    }).collect();
    for h in handles {
        h.join().unwrap();
    }
    println!("Final data: {:?}", *data.lock().unwrap());
    deep_recursion_or_large_arrays();
}