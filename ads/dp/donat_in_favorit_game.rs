use std::io;
use std::io::Read;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();

    let n: usize = match tokens.next() {
        Some(val) => val.parse().unwrap(),
        None => return,
    };

    let mut coins = Vec::new();
    for _i in 0..n {
        let num: usize = tokens.next().unwrap().parse().unwrap();
        coins.push(num);
    }

    let s: usize = tokens.next().unwrap().parse().unwrap();
    let inf = 999_999_999;
    let mut dp = vec![inf; s + 1];
    dp[0] = 0;

    for c in coins {
        if c <= s {
            for sum in c..=s {
                if dp[sum - c] + 1 < dp[sum] {
                    dp[sum] = dp[sum - c] + 1;
                }
            }
        }
    }

    dp[s] = if dp[s] >= inf { -1 } else { dp[s] };
    println!("{}", dp[s]);
}
