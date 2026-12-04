use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let mut arr = Vec::new();
    for word in line.split_whitespace() {
        let num: i32 = word.parse().unwrap();
        arr.push(num);
    }

    let mut up = 1;
    let mut down = 1;

    for i in 1..n {
        if arr[i] > arr[i - 1] {
            up = down + 1;
        } else if arr[i] < arr[i - 1] {
            down = up + 1;
        }
    }

    let temp = if up > down { up } else { down };

    println!("{}", n - temp);
}
