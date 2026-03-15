use std::io;

const MAX_AGE: i32 = 150;

fn main() {
    let mut input1: String = String::new();

    io::stdin()
        .read_line(&mut input1)
        .expect("Couldn't read the line");

    let current_year: i32 = input1.trim().parse()
        .expect("Please enter a number!");
    
    let mut input2: String = String::new();

    io::stdin()
        .read_line(&mut input2)
        .expect("Couldn't read the line");

    let birth_year: i32 = input2
        .trim()
        .parse()
        .expect("Please enter a number!");

    if birth_year > current_year {
        println!("Error! You entered a year of birth that is greater than the current year")
    } else {
        let age: i32 = current_year - birth_year;

        if age > MAX_AGE {
            println!("You have entered an incorrect birth year — your age is too high!")
        } else {
            println!("You are {age} years old.");
        }
    }
}