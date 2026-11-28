use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    for _step in 0..n {
        let mut line1 = String::new();
        io::stdin().read_line(&mut line1).unwrap();
        let mut s1 = Vec::new();
        for c in line1.trim().chars() {
            s1.push(c);
        }

        let mut line2 = String::new();
        io::stdin().read_line(&mut line2).unwrap();
        let mut s2 = Vec::new();
        for c in line2.trim().chars() {
            s2.push(c);
        }

        println!("{:?}", s1);
        println!("{:?}", s2);
    }
}
