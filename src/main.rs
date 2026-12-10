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
    age = 31;
    println!("My name is {} and I am {} years old.", first_name, age);


}
