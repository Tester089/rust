use std::io;

fn main() {
    let mut ns = Vec::new();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    for word in input.split_whitespace() {
        let num: usize = word.parse().unwrap();
        ns.push(num);
    }
    let n = ns[0];
    let s = ns[1];

    let mut arr = Vec::new();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    for word in input.split_whitespace() {
        let num: usize = word.parse().unwrap();
        arr.push(num);
    }

    let modulo: i64 = 998244353;
    let mut dp = vec![0i64; s + 1];
    let mut ans: i64 = 0;

    for i in 0..n {
        dp[0] = (dp[0] + 1) % modulo;

        let weight = arr[i];
        if weight <= s {
            for w in (weight..=s).rev() {
                dp[w] = (dp[w] + dp[w - weight]) % modulo;
            }
        }

        ans = (ans + dp[s]) % modulo;
    }

    println!("{}", ans);
}
