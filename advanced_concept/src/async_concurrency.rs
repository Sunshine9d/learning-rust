use std::sync::Arc;
use futures::future::join_all;
use reqwest;
use tokio;
use tokio::time::{Duration, sleep};
use tokio::sync::Semaphore;
async fn ping_url(url: &str) -> Result<reqwest::StatusCode, reqwest::Error> {
    let response = reqwest::get(url).await?;
    Ok(response.status())
}

async fn ping_urls(urls: Vec<&str>, max_concurrent_requests: usize) {
    let semaphore = Arc::new(Semaphore::new(max_concurrent_requests));
    let tasks: Vec<_> = urls
        .into_iter()
        .map( async |url| {
            let url = url.to_string();
            let permit = semaphore.clone().acquire_owned().await.unwrap();
            tokio::spawn( async move {
                println!(" URL: {}", url);
                match ping_url(&url).await {
                    Ok(status) => println!("URL: {} responded with status: {}", url, status),
                    Err(e) => println!("Error fetching URL: {}: {:?}", url, e),
                }
                drop(permit);
            })
        })
        .collect();
    // Wait for all tasks to complete concurrently
    // let results = join_all(tasks).await;
    let _ = join_all(tasks).await;
}

#[tokio::main]
pub async fn run() {
    // Spawn two tasks that will run concurrently
    let task1 = tokio::spawn(async {
        println!("Task 1: Starting");
        sleep(Duration::from_millis(1000)).await;
        println!("Task 1: Finished after 1 second");
        // "Task 1 result"
    });

    let task2 = tokio::spawn(async {
        println!("Task 2: Starting");
        sleep(Duration::from_millis(500)).await;
        println!("Task 2: Finished after 0.5 second");
        // "Task 2 result"
    });

    // Wait for both tasks to complete and get their results
    // let result1 = task1.await.unwrap();
    // let result2 = task2.await.unwrap();
    // println!("Results: {} and {}", result1, result2);
    let _ = tokio::join!(task1, task2);
    let urls = vec![
        "https://google.com",
        "https://rust-lang.org",
        "https://tokio.rs",
        "https://github.com",
        "https://reddit.com",
        "https://stackoverflow.com",
        "https://amazon.com",
        "https://microsoft.com",
        "https://mozilla.org",
        "https://apple.com",
        "https://google.com",
        "https://rust-lang.org",
        "https://tokio.rs",
        "https://github.com",
        "https://reddit.com",
    ];
    println!("Pinging URLs concurrently...");
    ping_urls(urls, 5).await;
    println!("All tasks completed!");
}
