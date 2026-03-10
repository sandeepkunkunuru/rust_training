/// # Async and Concurrency in Rust
///
/// ## Computer Science Concept: Threading vs Asynchronous Tasks
/// - **Threads (OS-Level):** Managed by the Operating System. Context switching between threads is expensive. 
///   Threads are "preemptive" (the OS can pause them anytime).
/// - **Async (User-Level):** Managed by a runtime (like `Tokio`). Tasks are "cooperative" (they yield control 
///   using `.await`). Thousands of tasks can run on a few threads. This is similar to how Node.js or Go handles concurrency.
///
/// ## Rust Concept: Send & Sync
/// These are special "marker traits" that tell the compiler if a type is safe to send to another thread 
/// (`Send`) or safe to share between threads (`Sync`).

use tokio::time::{sleep, Duration};
use tokio::sync::Mutex;
use std::sync::Arc;

async fn say_hello(id: u32) {
    println!("Task {}: Starting...", id);
    // Yielding point: The task is paused here, allowing other tasks to run.
    sleep(Duration::from_millis(500)).await;
    println!("Task {}: Done!", id);
}

#[tokio::main]
async fn main() {
    println!("--- Step 1: Basic Async Spawn (The 'Join' Pattern) ---");
    // `tokio::spawn` creates a new task that runs in the background.
    let h1 = tokio::spawn(say_hello(1));
    let h2 = tokio::spawn(say_hello(2));
    
    // `join!` waits for multiple futures simultaneously.
    let _ = tokio::join!(h1, h2);

    println!("\n--- Step 2: Shared State (The 'Arc-Mutex' Pattern) ---");
    /// ### Arc (Atomic Reference Counting)
    /// A smart pointer that allows **multiple ownership** across threads.
    /// When the count reaches zero, the memory is freed.
    /// 
    /// ### Mutex (Mutual Exclusion)
    /// A primitive for managing shared state. It ensures that only one task 
    /// can access the data at a time, preventing data races.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..10 {
        // Clone the pointer (not the data) to share with the new task.
        let counter = Arc::clone(&counter);
        let h = tokio::spawn(async move {
            // Lock the mutex. This returns a "Guard". 
            // When the guard goes out of scope, the mutex is automatically unlocked.
            let mut lock = counter.lock().await;
            *lock += 1;
            println!("Task {}: incremented counter to {}", i, *lock);
        });
        handles.push(h);
    }

    // Wait for all tasks to finish.
    for h in handles {
        let _ = h.await;
    }
    println!("Final Counter Value: {}", *counter.lock().await);

    println!("\n--- Step 3: Racing Tasks with Select! (Non-Deterministic Execution) ---");
    // `select!` returns as soon as the FIRST task finishes. Useful for timeouts or cancellation.
    let slow_task = async {
        sleep(Duration::from_secs(2)).await;
        "Slow task finished"
    };

    let fast_task = async {
        sleep(Duration::from_millis(100)).await;
        "Fast task finished"
    };

    tokio::select! {
        val = slow_task => println!("Winner: {}", val),
        val = fast_task => println!("Winner: {}", val),
    }
}
