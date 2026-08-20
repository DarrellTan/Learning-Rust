// fn main() {
//     let number = 3; 

//     if number < 5 {
//         println!("condition was true");
//     } else {
//         println!("condition was false");
//     }
// }

// If statements conditions has to be a bool value
// below funciton causes an error because number is an integer 
// fn main() {
//     let number = 3;

//     if number {
//         println!("number was three");
//     }
// }

// fixed version
// fn main() {
//     let number = 3;

//     if number == 3 {
//         println!("number was three");
//     }
// }

// fn main() {
//     let number = 6;

//     if number % 4 == 0 {
//         println!("number is divisible by 4");
//     } else if number % 3 == 0 {
//         println!("number is divisible by 3");
//     } else if number % 2 == 0 {
//         println!("number is divisible by 2");
//     } else {
//         println!("number is not divisible by 4, 3, or 2");
//     }
// }

// Using if in a let statement
// fn main() {
//     let condition = true;
//     let number = if condition { 5 } else { 6 };

//     println!("The value of number is: {number}");
// }

// However, both statements must have the same typing
// if not compiler error occurs like below
// fn main() {
//     let condition = true;

//     let number = if condition { 5 } else { "six" };

//     println!("The value of number is: {number}");
// }

// Using loops and returning values from loops
// fn main() {
//     let mut counter = 0;

//     let result = loop {
//         counter += 1;

//         println!("The counter value is: {counter}");

//         if counter == 10 {
//             break counter * 2;
//         }
//     };

//     println!("The result is {result}");
// }

// What is 'counting_up? 
// this is a loop label, so to prevent it from breaking the outer most loop
// fn main() {
//     let mut count = 0;
//     'counting_up: loop {
//         println!("count = {count}");
//         let mut remaining = 10;

//         loop {
//             println!("remaining = {remaining}");
//             if remaining == 9 {
//                 break;
//             }
//             if count == 2 {
//                 break 'counting_up;
//             }
//             remaining -= 1;
//         }

//         count += 1;
//     }
//     println!("End count = {count}");
// }

// Loops with while
// fn main() {
//     let mut number = 3;

//     while number !=0 {
//         println!("{number}!");

//         number -=1;
//     }
//     println!("LIFTOFF!!!");
// }

// Looping through collections with a while
// fn main() {
//     let a = [10, 20, 30, 40, 50];
//     let mut index = 0;

//     while index < 5 {
//         println!("the value at index : {} is: {}", index, a[index]);

//         index += 1;
//     }
// }

// Using .rev() to reverse a list 
// fn main () {
//     for number in (1..4).rev() {
//         println!("{number}!");
//     }
//     println!("LIFTOFF!!!");
// }

// Exercise 1 
// Convert temperatures between Farenheit and Celsius

use std::io;

fn main() {
    // Ask user if they would like to convert f to c or c to f
    println!("What would you like to convert? Please input the number");
    println!("1: Convert °F to °C");
    println!("2: Convert °C to °F");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    
    match input.trim() {
        "1" => {
            println!("What °F is it?");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            let temperature: f64 = input.trim().parse().expect("Please type a valid number");
            println!("The temperature is: {}°C", convert_farenheit_to_celsius(temperature));
        },
        "2" => {
            println!("What °C is it?");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Faied to read line");

            let temperature: f64 = input.trim().parse().expect("Please type a valid number");
            println!("The temperature is: {}°F", convert_celsius_to_farenheit(temperature));
        },
        _ => {
            println!("Input properly sonion");
        }

    }
    // println!("{}", convert_farenheit_to_celsius(67.0));
}

fn convert_farenheit_to_celsius(farenheit: f64) -> f64{
    (farenheit - 32.0) * (5.0/9.0)
}

fn convert_celsius_to_farenheit(celsius: f64) -> f64 {
    (celsius * 1.8) + 32.0
}