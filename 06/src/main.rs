use std::fs;

fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    // let mut lines: Vec<String> = contents.lines().map(|x| x.to_string()).collect();
    // let mut values: Vec<u64> = lines
    //     .first()
    //     .unwrap()
    //     .split_whitespace()
    //     .map(|x| x.parse::<u64>().unwrap())
    //     .collect();
    // let operators: Vec<&str> = lines.last().unwrap().split_whitespace().collect();
    // for line in &lines[1..lines.len() - 1] {
    //     let tmp_values: Vec<u64> = line
    //         .split_whitespace()
    //         .map(|x| x.parse::<u64>().unwrap())
    //         .collect();
    //     for (i, value) in tmp_values.iter().enumerate() {
    //         if operators[i] == "+" {
    //             values[i] += value;
    //         } else if operators[i] == "*" {
    //             values[i] *= value;
    //         } else {
    //             panic!("Panik!");
    //         }
    //     }
    // }
    // println!("Sum: {}", values.iter().sum::<u64>());

    let lines: Vec<Vec<u8>> = contents.lines().map(|l| l.as_bytes().to_vec()).collect();

    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);

    let mut total: u64 = 0;
    let mut current: u64 = 0;
    let mut operator = "";
    for col in 0..max_len {
        let mut column: Vec<char> = vec![];
        for line in &lines {
            if let Some(b) = line.get(col) {
                column.push(*b as char);
                print!("{}", *b as char);
            }
        }
        println!();

        if column.iter().all(|x| *x == ' ') {
            println!("Empty!");
            operator = "";
            total += current;
            current = 0;
        } else {
            let s = column[..column.len() - 1].iter().collect::<String>();
            let stripped = s.split_whitespace().collect::<Vec<&str>>()[0];
            let num: u64 = stripped.parse().unwrap();
            println!("num: {}", num);

            let o = column.last().unwrap();
            if *o as char == '+' {
                println!("New operator +");
                operator = "+";
                current = num;
            } else if *o as char == '*' {
                println!("New operator *");
                operator = "*";
                current = num;
            } else if operator == "+" {
                current += num;
            } else if operator == "*" {
                current *= num;
            }
        }
        println!("New current:{}", current);
        if col == max_len - 1 {
            total += current;
        }
    }
    println!("Total {}", total);
}
