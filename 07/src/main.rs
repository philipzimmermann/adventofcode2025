use std::fs;

fn print_line(line: &String, beams: &Vec<i32>) {
    for i in 0..line.len() {
        let c = line.chars().nth(i).unwrap();
        if c != '.' {
            print!("{}", c);
        } else if beams[i] > 0 {
            print!("{}", beams[i]);
        } else {
            print!(".");
        }
        if i == line.len() - 1 {
            println!();
        }
    }
}

fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let lines: Vec<String> = contents.lines().map(|x| x.to_string()).collect();
    let cols = lines[0].len();
    let mut prev_beams = vec![0; cols];
    let mut split_count = 0;
    let mut paths: Vec<usize> = vec![];
    for line in &lines {
        let mut next_beams: Vec<i64> = vec![0; cols];
        for i in 0..cols {
            let cur_char = line.chars().nth(i).unwrap();
            if cur_char == 'S' {
                next_beams[i] = 1;
                paths.push(i);
            }
            if prev_beams[i] > 0 {
                if cur_char == '^' {
                    split_count += 1;
                    if i < cols {
                        next_beams[i + 1] += prev_beams[i];
                    }
                    if i > 0 {
                        next_beams[i - 1] += prev_beams[i];
                    }
                } else {
                    next_beams[i] += prev_beams[i];
                }
            }
        }
        // print_line(line, &next_beams);
        prev_beams = next_beams;
    }
    println!("{}", split_count);

    let path_count: i64 = prev_beams.iter().sum();
    println!("Number of paths: {}", path_count);
}
