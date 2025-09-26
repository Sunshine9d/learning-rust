use tokio::time::{Duration, sleep};
use tokio::join;
use tokio::select;
async fn simple_delay() {
    sleep(Duration::from_millis(2000)).await;
    println!("Delay complete!");
}

async fn return_value() -> &'static str {
    "Hello, Async!"
}

async fn concurrent_task() {
    println!("Running concurrently");
}

async fn error_handling_task() -> Result<(), &'static str> {
    Err("An error occurred")

}

async fn task_one() {
    sleep(Duration::from_secs(2)).await;
    println!("Task one completed");
}
async fn task_two() {
    sleep(Duration::from_secs(3)).await;
    println!("Task two completed");
}

async fn fast_task() {
    sleep(Duration::from_secs(1)).await;
    println!("Fast task completed");
}
async fn slow_task() {
    sleep(Duration::from_secs(3)).await;
    println!("Slow task completed");
}

async fn ping_url1(url: &str) -> Result<reqwest::StatusCode, reqwest::Error> {
    let response = reqwest::get(url).await?;
    Ok(response.status())
}

async fn ping_urls1(urls: Vec<&str>) {
    let handles = urls
        .into_iter()
        .map(|url| {
            let url = url.to_string();
            tokio::spawn(async move {
                println!("Pinging URL: {}", url);
                match ping_url1(&url).await {
                    Ok(status) => println!("{} -> {}", url, status),
                    Err(e) => println!("{} -> {:?}", url, e),
                }
            })
        })
        .collect::<Vec<_>>();
    // Wait for all tasks to complete concurrently
    for handle in handles {
        let _ = handle.await.unwrap();
    }
}

async fn short_delay() {
    sleep(Duration::from_millis(1000)).await;
    println!("Short delay complete");
}

async fn long_delay() {
    sleep(Duration::from_secs(3)).await;
    println!("Long delay complete");
}
#[tokio::main]
pub async fn run() {
    // Async function that simulates a s
    // implement delay using Tokio's sleep function
    simple_delay().await;

    // Async function that returns a Future with a specified value
    let value = return_value().await;
    println!("{}", value);

    // Use tokio::spawn to run an async function concurrently
    tokio::spawn(async {
        concurrent_task().await;
    });
    println!("Task spawned");

    // Implement a function that uses the move keyword in an async closure
    let data = vec![1, 2, 3];
    tokio::spawn(async move {
        println!("Data: {:?}", data);
    }).await.unwrap();

    // Demonstrate basic error handling in an async function
    match error_handling_task().await {
        Ok(_) => println!("Task completed successfully"),
        Err(e) => println!("Error: {}", e),
    }

    // Async function that spawns multiple tasks
    // and waits for them to complete using join!
    join!(task_one(), task_two());
    println!("Both tasks completed");
    println!("Both tasks completed");

    // Async function that uses select! to handle multiple futures

    select! {
        _ = fast_task() => println!("Fast task finished first"),
        _ = slow_task() => println!("Slow task finished first"),
    }

    // Handling Concurrent HTTP Requests with tokio::spawn
    let urls = vec![
        "https://www.rust-lang.org",
        "https://www.google.com",
        "https://www.github.com",
        "https://thisurldoesnotexist.xyz",
    ];
    println!("Pinging URLs...");
    ping_urls1(urls).await;
    println!("Done!");

    // Async functions that sleep for different durations
    // and print a message using join macro
    join!(short_delay(), long_delay());
    println!("All tasks completed");

    // Async function that performs an HTTP request
    // using reqwest and handles the response
    let response = reqwest::get("https://httpbin.org/get").await;
    match response {
        Ok(resp) => {
            println!("Response: {:?}", resp.text().await);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
}
