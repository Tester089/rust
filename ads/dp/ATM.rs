use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut coins = Vec::new();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    for word in input.split_whitespace() {
        let num: usize = word.parse().unwrap();
        coins.push(num);
    }

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let s: usize = input.trim().parse().unwrap();

    let inf = 1231651354;
    let mut dp = vec![inf; s + 1];
    let mut last_coin = vec![0; s + 1];
    dp[0] = 0;

    for i in 0..n {
        let c = coins[i];
        if c <= s {
            for sum in c..=s {
                if dp[sum - c] + 1 < dp[sum] {
                    dp[sum] = dp[sum - c] + 1;
                    last_coin[sum] = c;
                }
            }
        }
    }

    if dp[s] == inf {
        println! {"-1"};
    } else {
        println!("{}", dp[s]);
        let mut cur = s;
        while cur > 0 {
            print!("{} ", last_coin[cur]);
            cur -= last_coin[cur];
        }
    }
}
