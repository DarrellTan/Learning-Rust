// 3.1 Variables and Mutability
// fn main() {
//     let mut x = 5;
//     println!("The value of x is: {x}");
//     x = 6;
//     println!("The value of x is: {x}");
// }

// 3.2 Data Types
// fn main() {
//     let x = 2.0;
//     println!("{x}");
//     let y: f32 = 3.0;
//     println!("{y}");
// }

// Numeric Operations
// fn main() {
//     // addition
//     let sum = 5 + 10;
//     println!("{sum}");

//     // substraction
//     let difference = 95.5 - 4.3;
//     println!("{difference}");

//     // multiplication
//     let product = 4 * 30;
//     println!("{product}");

//     // division 
//     let quotient = 56.7 / 32.2;
//     println!("{quotient}");
//     let truncated = -5 / 3;
//     println!("{truncated}");

//     // remainder
//     let remainder = 43 % 5;
//     println!("{remainder}");
// }

// Boolean Type
// Is Rust able to assume types when not explicitly defined? 
// If so is there a runtime error?
// fn main() {
//     let t = true;
//     let f: bool = false;
//     println!("{t}");
// }

// Char Type
// fn main() {
//     let p = "z";
//     let c = 'z';
//     let z: char = 'ℤ'; // with explicit type annotation
//     let heart_eyed_cat = '😻';

//     // oh defining with "" is a str
//     // meanwhile defining with '' is a char
//     // str is utf-32 while char is utf-8 which takes more memory
//     println!("The type of p is: {}", std::any::type_name_of_val(&p));
//     println!("The type of c is: {}", std::any::type_name_of_val(&c));
//     println!("The type of z is: {}", std::any::type_name_of_val(&z));
//     println!("The type of heart_eyed_cat is: {}", std::any::type_name_of_val(&heart_eyed_cat));
// }

// Tuple Type
// Tuple is a data structure which can hold multiple elements
// fn main() {
//     let tup: (i32, f64, u8) = (500, 6.4, 1);

//     // This is how you destructure a tuple
//     let (x, y, z) = tup;

//     println!("The value of x: {x}");
//     println!("The value of z: {y}");
//     println!("The value of z: {z}");
// }

// Accessing individual values of tuples.
// fn main() {
//     let x: (i32, f64, u8) = (500, 6.4, 1);

//     let five_hundred = x.0;

//     let six_point_four = x.1;

//     let one = x.2;

//     println!("Values: {}, {}, {}", five_hundred, six_point_four, one);
// }


// Arrays 
// fn main() {
//     let a = [1, 2, 3, 4, 5];
//     println!("{:?}", a);
// }

use std::io;

fn main() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}