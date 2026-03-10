/// # Lifetimes Deep Dive in Rust
///
/// ## Computer Science Concept: Dangling Pointers
/// In languages like C++, a "dangling pointer" occurs when memory is freed but 
/// a pointer still points to it. Accessing this leads to crashes or security vulnerabilities.
/// 
/// ## Rust Concept: Lifetimes
/// Lifetimes are **labels** for the compiler's borrow checker. 
/// They don't change how long a value lives; instead, they *prove* to the compiler 
/// that a reference will always point to valid memory.

/// ### Struct with Lifetimes
/// A struct with a lifetime parameter `'a` means: "This struct CANNOT outlive the 
/// reference it contains." This is like saying a `Book` cannot exist if its `Page` is destroyed.
struct Person<'a> {
    name: &'a str,
}

/// ### Function with Explicit Lifetimes
/// `longest<'a, 'b, 'out>(x: &'a str, y: &'b str) -> &'out str`
/// The return value must be valid for at least `'out`. 
/// Since we don't know which string will be returned (x or y), the result 
/// is limited by the SHORTER of the two lifetimes.
fn longest<'a, 'b, 'out>(x: &'a str, y: &'b str) -> &'out str 
where 
    'a: 'out, // 'a must outlive 'out
    'b: 'out, // 'b must outlive 'out
{
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

/// ### Lifetime Elision (Implicit Lifetimes)
/// The compiler follows three rules (the Elision rules) to automatically infer lifetimes.
/// This makes code more readable while maintaining safety.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

fn main() {
    println!("--- Step 1: Struct with Lifetimes ---");
    let name = String::from("Alice");
    let p = Person { name: &name }; // name is valid while Person is valid.
    println!("Person name: {}", p.name);

    println!("\n--- Step 2: Multiple Lifetimes & Scope ---");
    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is: {}", result);
    } // string2 is dropped here.

    // If we tried to use `result` OUTSIDE this scope, the compiler would stop us 
    // because it knows `result` might have pointed to `string2`.

    println!("\n--- Step 3: Lifetime Elision ---");
    let my_string = String::from("Hello World");
    let word = first_word(&my_string);
    println!("First word: {}", word);

    println!("\n--- Step 4: 'static Lifetime ---");
    // 'static is a special lifetime that lives for the ENTIRE duration of the program.
    // Hardcoded strings in the binary are 'static.
    let s: &'static str = "I live forever in the binary's data segment.";
    println!("{}", s);
}
