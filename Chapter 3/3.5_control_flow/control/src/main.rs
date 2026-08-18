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
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}