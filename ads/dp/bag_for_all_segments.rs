use std::io;

fn main() {

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut w = Vec::new();
    let mut line = String::new();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    for word in input.split_whitespace() {
        let num: i32 = word.parse().unwrap();
        w.push(num);
    }

}