/// # Advanced Ownership and Borrowing in Rust
///
/// ## Computer Science Concept: RAII (Resource Acquisition Is Initialization)
/// Rust uses RAII to manage memory. When an object is created, it acquires resources (like heap memory).
/// When it goes out of scope, its `drop` method is called, and resources are automatically freed.
/// This prevents memory leaks without needing a Garbage Collector (GC).
///
/// ## Rust Concept: Ownership
/// 1. Each value in Rust has a variable that's called its owner.
/// 2. There can only be one owner at a time.
/// 3. When the owner goes out of scope, the value will be dropped.

#[derive(Debug)]
struct HeavyResource {
    name: String,
    data: Vec<u8>,
}

impl HeavyResource {
    /// Allocates memory on the **Heap**.
    /// 
    /// **Stack vs Heap:** 
    /// - Stack: Fast, fixed-size, managed by the CPU (LIFO). Stores local variables and pointers.
    /// - Heap: Flexible size, slower, managed by the programmer (or Rust's ownership system). Stores large or dynamic data.
    fn new(name: &str) -> Self {
        println!("Allocating HeavyResource: {}", name);
        Self {
            name: name.to_string(), // name is stored on the heap
            data: vec![0; 1024],    // 1KB of data on the heap
        }
    }
}

/// The `Drop` trait is Rust's version of a destructor.
/// It is called automatically when a value goes out of scope.
impl Drop for HeavyResource {
    fn drop(&mut self) {
        println!("Dropping HeavyResource: {}", self.name);
    }
}

fn main() {
    println!("--- Step 1: Ownership Transfer (Move Semantics) ---");
    // In C++, copying a pointer leads to "Double Free" errors if not careful.
    // In Rust, assigning r1 to r2 "moves" the ownership.
    let r1 = HeavyResource::new("Resource 1");
    let r2 = r1; // Ownership moves here. r1 is now "uninitialized".
    
    // println!("{:?}", r1); // COMPILE ERROR: Use of moved value. This prevents memory corruption at compile time!
    println!("r2 is: {:?}", r2.name);

    println!("\n--- Step 2: Immutable Borrowing (The 'Read-Only' Rule) ---");
    // You can have as many immutable borrows (&T) as you want.
    // This is like a shared lock in database theory.
    let r3 = HeavyResource::new("Resource 3");
    let b1 = &r3; 
    let b2 = &r3;
    println!("Borrowed r3 (b1): {}, (b2): {}", b1.name, b2.name);

    println!("\n--- Step 3: Mutable Borrowing (The 'Exclusive' Rule) ---");
    // You can have EXACTLY ONE mutable borrow (&mut T) at a time.
    // This prevents "Data Races": two threads/parts of code writing to the same memory simultaneously.
    let mut r4 = HeavyResource::new("Resource 4");
    {
        let m1 = &mut r4;
        m1.name = String::from("Resource 4 (Updated)");
        // let m2 = &mut r4; // COMPILE ERROR: Cannot have two mutable borrows.
        // let b1 = &r4;     // COMPILE ERROR: Cannot borrow as immutable while a mutable borrow exists.
        println!("Mutated r4 via m1: {}", m1.name);
    } // m1's scope ends here. The "exclusive lock" is released.

    let b3 = &r4; // Now we can borrow again.
    println!("Borrowed r4 (b3): {}", b3.name);

    println!("\n--- Step 4: Heap Allocation with Box ---");
    // `Box<T>` is a smart pointer that points to data on the heap.
    // Use it when you have a large struct you want to move without copying the whole data,
    // or when you have a recursive type whose size isn't known at compile time.
    let boxed_r = Box::new(HeavyResource::new("Boxed Resource"));
    println!("Boxed Resource Name: {}", boxed_r.name);
    
    // Everything is dropped in reverse order of creation at the end of main.
}
