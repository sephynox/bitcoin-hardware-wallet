//! Example demonstrating how to get better backtraces with esp_backtrace
//!
//! This example shows how to:
//! 1. Configure esp_backtrace for better error reporting
//! 2. Trigger different types of errors to see the backtrace in action

use esp_println::println;
use log::{error, info};

/// Function that will cause a stack overflow
fn recursive_function(depth: usize) -> usize {
    // Print current depth to track progress
    if depth % 100 == 0 {
        println!("Recursion depth: {}", depth);
    }
    
    // Recursive call that will eventually overflow the stack
    recursive_function(depth + 1) + 1
}

/// Function that will cause a division by zero
fn divide_by_zero() {
    let a = 10;
    let b = 0;
    
    // This will cause a division by zero panic
    let _result = a / b;
}

/// Function that will cause a null pointer dereference
fn null_pointer_dereference() {
    unsafe {
        // This will cause a null pointer dereference
        let ptr: *const u32 = std::ptr::null();
        let _value = *ptr;
    }
}

/// Function that will cause an out of bounds access
fn out_of_bounds_access() {
    let array = [1, 2, 3];
    
    // This will cause an index out of bounds panic
    let _value = array[10];
}

/// Function that will cause a stack canary violation
fn stack_canary_violation() {
    // Create a large array on the stack
    let mut large_array = [0u8; 4096];
    
    // Write beyond the end of the array (buffer overflow)
    unsafe {
        for i in 0..4200 {
            *large_array.as_mut_ptr().add(i) = i as u8;
        }
    }
}

/// Example showing how to trigger different types of errors
/// to see the backtrace in action
pub fn demonstrate_backtrace() {
    info!("Starting backtrace demonstration");
    info!("Each function below will cause a different type of error");
    info!("The esp_backtrace crate will print a backtrace when the error occurs");
    
    println!("\nChoose an error type to trigger:");
    println!("1. Stack overflow (recursive function)");
    println!("2. Division by zero");
    println!("3. Null pointer dereference");
    println!("4. Out of bounds access");
    println!("5. Stack canary violation");
    
    // In a real application, you would get user input here
    // For this example, we'll just trigger one of the errors
    
    let error_type = 4; // Change this to test different errors
    
    match error_type {
        1 => {
            println!("Triggering stack overflow...");
            let _result = recursive_function(0);
        },
        2 => {
            println!("Triggering division by zero...");
            divide_by_zero();
        },
        3 => {
            println!("Triggering null pointer dereference...");
            null_pointer_dereference();
        },
        4 => {
            println!("Triggering out of bounds access...");
            out_of_bounds_access();
        },
        5 => {
            println!("Triggering stack canary violation...");
            stack_canary_violation();
        },
        _ => {
            error!("Invalid error type selected");
        }
    }
}
