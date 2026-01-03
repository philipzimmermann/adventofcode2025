use std::{
    cmp::{max, min},
    fs,
};

fn accessible(lines: &Vec<String>, x_center: i32, y_center: i32) -> bool {
    // println!("Checking {} {}", x_center, y_center);
    let mut sum = 0;
    for x in x_center - 1..x_center + 2 {
        for y in y_center - 1..y_center + 2 {
            // println!("{} {}", x, y);
            if x == x_center && y == y_center
                || x < 0
                || y < 0
                || x >= lines[0].len() as i32
                || y >= lines.len() as i32
            {
                continue;
            }
            let ch = lines[y as usize].chars().nth(x as usize).unwrap();
            if ch == '@' {
                sum += 1;
            }
        }
    }
    sum < 4
}

fn count_accessible(lines: &Vec<String>) -> i32 {
    let mut sum = 0;
    for x in 0..lines[0].len() {
        for y in 0..lines.len() {
            let ch = lines[y].chars().nth(x).unwrap();
            if ch == '@' && accessible(lines, x as i32, y as i32) {
                sum += 1;
            }
        }
    }
    sum
}
fn count_papers(lines: &Vec<String>) -> i32 {
    let mut sum = 0;
    for x in 0..lines[0].len() {
        for y in 0..lines.len() {
            let ch = lines[y].chars().nth(x).unwrap();
            if ch == '@' {
                sum += 1;
            }
        }
    }
    sum
}
fn remove_accessible(lines: &mut Vec<String>) {
    for x in 0..lines[0].len() {
        for y in 0..lines.len() {
            let ch = lines[y].chars().nth(x).unwrap();
            if ch == '@' && accessible(&lines, x as i32, y as i32) {
                let mut chars: Vec<char> = lines[y].chars().collect();
                chars[x] = 'x';
                lines[y] = chars.into_iter().collect();
            }
        }
    }
}
fn main() {
    let file_path = "input2.txt";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let mut lines: Vec<String> = contents.lines().map(|x| x.to_string()).collect();
    let papers_start = count_papers(&lines);
    let mut accessible = count_accessible(&lines);
    while accessible > 0 {
        println!("Accesible: {}", accessible);
        remove_accessible(&mut lines);
        accessible = count_accessible(&lines);
    }

    println!("Removed: {}", papers_start - count_papers(&lines));
}
