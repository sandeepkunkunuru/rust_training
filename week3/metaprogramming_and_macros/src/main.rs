/// # Metaprogramming and Macros in Rust
///
/// ## Computer Science Concept: Metaprogramming
/// Metaprogramming is **writing code that writes code**. 
/// It's a way to abstract patterns that are too complex for normal functions or generics.
/// 
/// ## Rust Concept: Macros vs Functions
/// - **Functions:** Operate on values at runtime. They have fixed signatures and are 
///   called during program execution.
/// - **Macros:** Operate on the **AST (Abstract Syntax Tree)** at compile-time. 
///   They expand into actual code before the program is compiled. 
///   Macros can have a variable number of arguments and can define new syntax.

/// ### Declarative Macros (`macro_rules!`)
/// A pattern-matching system for code. When you call the macro, 
/// the compiler matches the pattern and replaces it with the code block.
macro_rules! my_vec {
    // Pattern: Match zero or more expressions separated by commas.
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x); // Repeat this line for each matched expression.
            )*
            temp_vec
        }
    };
}

/// ### Macro for Code Generation
/// This macro generates multiple functions based on the names provided.
/// This reduces "boilerplate" code, which is repetitive code that's hard to maintain.
macro_rules! create_functions {
    ($($name:ident),*) => {
        $(
            fn $name() {
                // `stringify!` is a built-in macro that turns a name into a string literal.
                println!("Function {} was called!", stringify!($name));
            }
        )*
    };
}

create_functions!(foo, bar, baz); // This generates 3 separate functions at compile-time.

/// ### Const Generics (Advanced Type System)
/// Const generics allow types to be parameterized by **constant values** (not just types).
/// This is highly efficient because the compiler knows the size of the data at compile-time.
/// It's like a C++ template with an integer parameter.
struct FixedBuffer<T, const SIZE: usize> {
    data: [T; SIZE], // This is an array, not a Vec. Arrays have a fixed size on the Stack.
}

impl<T: Default + Copy, const SIZE: usize> FixedBuffer<T, SIZE> {
    fn new() -> Self {
        Self {
            data: [T::default(); SIZE],
        }
    }

    fn size(&self) -> usize {
        SIZE
    }
}

fn main() {
    println!("--- Step 1: Declarative Macros (Syntax Expansion) ---");
    // `my_vec!` looks like a function but can handle variable arguments without a `Vec`.
    let v = my_vec![1, 2, 3, 4, 5];
    println!("Vector from macro: {:?}", v);

    println!("\n--- Step 2: Generated Functions (Boilerplate Reduction) ---");
    foo();
    bar();
    baz();

    println!("\n--- Step 3: Const Generics (Compile-Time Optimization) ---");
    // `FixedBuffer<i32, 10>` is a DIFFERENT TYPE than `FixedBuffer<i32, 20>`.
    let buffer = FixedBuffer::<i32, 10>::new();
    println!("Buffer size: {}", buffer.size());
    
    // This buffer's data is also stored on the Stack because its size is known.
    let small_buffer = FixedBuffer::<u8, 256>::new();
    println!("Small buffer size: {}", small_buffer.size());
}
