use std::io;

fn main() {
    let mut line1 = String::new();
    io::stdin().read_line(&mut line1).unwrap();
    let mut nm = Vec::new();
    for word in line1.split_whitespace() {
        let num: usize = word.parse().unwrap();
        nm.push(num);
    }

    let n = nm[0];
    let m = nm[1];

    let mut a = Vec::new();
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    for word in line.split_whitespace() {
        let num: i32 = word.parse().unwrap();
        a.push(num);
    }

    let mut b = Vec::new();
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    for word in line.split_whitespace() {
        let num: i32 = word.parse().unwrap();
        b.push(num);
    }

    let mut dp = vec![0; m];

    for i in 0..n {
        let mut cur_max = 0;
        for j in 0..m {
            if a[i] == b[j] {
                if cur_max + 1 > dp[j] {
                    dp[j] = cur_max + 1;
                }
            }
            if a[i] > b[j] {
                if dp[j] > cur_max {
                    cur_max = dp[j];
                }
            }
        }
    }

    let mut ans = 0;
    for j in 0..m {
        if dp[j] > ans {
            ans = dp[j];
        }
    }

    println!("{}", ans);
}
