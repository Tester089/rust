use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

fn rand(seed: u64) -> u64 {
    (seed * 19937 + 12345) % 2147483647
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;

    let mut w = Vec::new();
    while w.len() < n {
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        for word in line.split_whitespace() {
            let num: i32 = word.parse().unwrap();
            w.push(num);
        }
    }

    w.sort_unstable();
    w.reverse();

    let mut sum1 = 0;
    let mut sum2 = 0;
    let mut picked = vec![1; n];
    for i in 0..n {
        if sum1 <= sum2 {
            sum1 += w[i];
            picked[i] = 1;
        } else {
            sum2 += w[i];
            picked[i] = 2;
        }
    }

    let mut best_ans = (sum1 - sum2).abs();
    let min_possible = (sum1 + sum2) % 2;
    let mut temperature: f64 = 20.0;

    for _step in 0..10000000 {
        if best_ans <= min_possible {
            break;
        }

        seed = rand(seed);
        let idx1 = (seed as usize) % n;
        seed = rand(seed);
        let idx2 = (seed as usize) % n;
        let mut new_sum1 = sum1;
        let mut new_sum2 = sum2;

        if picked[idx1] == 1 {
            new_sum1 -= w[idx1];
            new_sum2 += w[idx1];
        } else {
            new_sum1 += w[idx1];
            new_sum2 -= w[idx1];
        }

        let do_swap = _step % 2 == 0 && picked[idx1] != picked[idx2];
        if do_swap {
            if picked[idx2] == 1 {
                new_sum1 -= w[idx2];
                new_sum2 += w[idx2];
            } else {
                new_sum1 += w[idx2];
                new_sum2 -= w[idx2];
            }
        }

        let cur_diff = (sum1 - sum2).abs();
        let new_diff = (new_sum2 - new_sum1).abs();

        if new_diff < best_ans {
            best_ans = new_diff;
        }

        seed = rand(seed);
        let rnd = (seed % 100000) as f64 / 100000.0;
        let prob = ((cur_diff - new_diff) as f64 / temperature).exp();

        if new_diff <= cur_diff || rnd < prob {
            sum1 = new_sum1;
            sum2 = new_sum2;
            picked[idx1] = if picked[idx1] == 1 { 2 } else { 1 };
            if do_swap {
                picked[idx2] = if picked[idx2] == 1 { 2 } else { 1 };
            }
        }

        temperature *= 0.99995;
        if temperature < 0.01 {
            temperature = 5.0;
        }
    }

    println!("{}", best_ans);
}
