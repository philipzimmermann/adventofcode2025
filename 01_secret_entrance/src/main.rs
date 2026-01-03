use std::fs;
use std::{thread, time};

fn main() {
    let file_path = "input.txt";
    let mut value = 50;
    let mut counter = 0;
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    for element in contents.lines() {
        let c = element.chars().next().unwrap();
        let mut n: i32 = element[1..].parse().unwrap(); // 123
        if c == 'L' {
            n = -n;
        }
        println!("Adding: {n}");
        let prev = value;
        while n > 100 {
            counter += 1;
            println!("N over 100. increasing counter to {counter}");
            n -= 100;
        }
        while n < -100 {
            counter += 1;
            println!("N under -100. increasing counter to {counter}");
            n += 100;
        }
        value += n;
        if value == 0 {
            counter += 1;
            println!("value==0. increasing counter to {counter}");
        }
        if value >= 100 {
            value -= 100;
            counter += 1;
            println!("value over 100. increasing counter to {counter}");
        }
        if value < 0 {
            value += 100;
            if prev != 0 {
                counter += 1;
                println!("value went under 0. increasing counter to {counter}");
            }
        }
        println!("New value: {value}");
        // thread::sleep(time::Duration::from_secs(1));
    }
    println!("Read File!");
    println!("Result: {counter}");
}
