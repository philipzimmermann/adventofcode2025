use std::fs;
// Part 1
/*
fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let parts: Vec<&str> = contents.split(",").collect();
    let mut count: i64 = 0;
    for part in parts {
        let nums: Vec<i64> = part.split('-').map(|p| p.parse::<i64>().unwrap()).collect();
        for num in nums[0]..nums[1] + 1 {
            let str_num: String = num.to_string();
            let len = str_num.len();
            if len % 2 != 0 {
                continue;
            }
            let mid = len / 2;
            if &str_num[..mid] == &str_num[mid..] {
                count += num;
            }
        }
    }
    println!("{}", count);
}
*/

// Part 2
fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let parts: Vec<&str> = contents.split(",").collect();
    let mut count: i64 = 0;
    for part in parts {
        let nums: Vec<i64> = part.split('-').map(|p| p.parse::<i64>().unwrap()).collect();
        'outer: for num in nums[0]..nums[1] + 1 {
            let str_num: String = num.to_string();
            let len = str_num.len();
            // println!("num: {}", num);
            'inner: for divisor in 2..len + 1 {
                if len % divisor != 0 {
                    continue 'inner;
                }
                // println!("divisor: {}", divisor);
                let chunk_size = len / divisor;
                let first = &str_num[..chunk_size];
                let chunks_equal = str_num
                    .as_bytes()
                    .chunks(chunk_size)
                    .all(|c| c == first.as_bytes());
                if chunks_equal {
                    // println!("invalid!: {}", num);
                    count += num;
                    continue 'outer;
                }
            }
        }
    }
    println!("{}", count);
}
