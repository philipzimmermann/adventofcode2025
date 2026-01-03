use std::fs;

// Part 1
// fn compute_joltage(line: &str) -> u32 {
//     let digits: Vec<u32> = line
//         .chars()
//         .filter_map(|c| c.to_digit(10)) // keep only digits
//         .collect();

//     if digits.len() < 2 {
//         panic!("Oh no!");
//     }

//     let (mut max1_index, &max1) = digits[..digits.len() - 1]
//         .iter()
//         .rev()
//         .enumerate()
//         .max_by_key(|(_, &v)| v)
//         .unwrap();
//     max1_index = (digits.len() - 1) - max1_index - 1;

//     let max2 = digits[max1_index + 1..].iter().max().unwrap();
//     println!("{} {}   index {}", max1, max2, max1_index);

//     max1 * 10 + max2
// }

fn compute_joltage(line: &str) -> u64 {
    let digits: Vec<u64> = line
        .chars()
        .filter_map(|c| c.to_digit(10)) // keep only digits
        .map(|x| x as u64)
        .collect();

    if digits.len() < 12 {
        panic!("Oh no!");
    }

    let mut prev_max_index = 0;
    let mut sum: u64 = 0;
    for i in (1..13).rev() {
        let subdigits = &digits[prev_max_index..digits.len() - i + 1];
        let (max_index, &max) = subdigits
            .iter()
            .rev()
            .enumerate()
            .max_by_key(|(_, &v)| v)
            .unwrap();
        let new_max_index = subdigits.len() - max_index + prev_max_index;
        println!(
            "max from {}:{} is {}  index:{}",
            prev_max_index,
            digits.len() - i,
            max,
            new_max_index
        );
        prev_max_index = new_max_index;
        sum = sum * 10 + max;
    }
    return sum;
}

fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let sum: u64 = contents.lines().map(|x| compute_joltage(x)).sum();
    println!("{}", sum);
}
