fn main() {
    println!("Hello, world!");
    print!("I am learning ");
    print!("Rust!\n");

    // Learning variables
    let name: &str = "Nathan";
    let age: i32 = 55;
    println!("My name is {} and I am {} years old.", name, age);

    // learning to charge variables!

    let mut x = 5;
    println!("Before: {}", x);

    x = 15;
    println!("After: {}", x);

    /*
    Style	Example	Used in Rust for
snake_case	first_name, total_score: Variables and functions
UPPER_SNAKE_CASE:	MAX_SPEED	Constants
UpperCamelCase:	Person, Direction	Structs and enums (you will learn about them later)
     */

    /*
    CODE CHALLENGE:
    1.Create a variable named first_name with the value "John"
    2.Create a mutable variable named age with the value 30
    3.Change the value of age to 31
    4.Use println!() with two {} to print John is 31 years old.
     */

    let first_name = "John";
    let mut age = 30;
    println!("Before: {}", age);
    age = 31;
    println!("My name is {} and I am {} years old.", first_name, age);

    /*
    Numbers
Number types are divided into two groups: integer types and floating point types.

Integers (i32 and u32)
Integer types are used to store whole numbers without decimals.

Two common integer types are i32 and u32:

i32 can store positive and negative whole numbers
u32 can only store zero or positive whole numbers
     */

    /*
    DATA TYPES:!!!!
    let my_num: i32 = 5;          // integer
    let my_double: f64 = 5.99;    // float
    let my_letter: char = 'D';    // character
    let my_bool: bool = true;     // boolean
    let my_text: &str = "Hello";  // string
     */


}
