use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

fn rand(mut seed: u64) -> u64 {
    seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    seed ^ (seed >> 32)
}

fn karmarkar_karp(w: &Vec<i32>) -> i32 {
    let mut heap = w.clone();
    heap.sort_unstable();
    while heap.len() > 1 {
        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        let diff = (a - b).abs();
        let mut pos = 0;
        while pos < heap.len() && heap[pos] < diff {
            pos += 1;
        }
        heap.insert(pos, diff);
    }
    if heap.is_empty() { 0 } else { heap[0] }
}

fn quantum_tunnel(w: &Vec<i32>, total_sum: i32) -> i32 {
    let target = (total_sum / 2) as usize;
    let words = target / 64 + 2;
    let mut wave = vec![0u64; words];
    wave[0] = 1u64;

    for &stone in w {
        let val = stone as usize;
        if val == 0 || val > target {
            continue;
        }
        let word_shift = val / 64;
        let bit_shift = val % 64;

        if bit_shift == 0 {
            for idx in (word_shift..words).rev() {
                wave[idx] |= wave[idx - word_shift];
            }
        } else {
            for idx in (word_shift..words).rev() {
                let mut v = wave[idx - word_shift] << bit_shift;
                if idx > word_shift {
                    v |= wave[idx - word_shift - 1] >> (64 - bit_shift);
                }
                wave[idx] |= v;
            }
        }
    }

    for s in (0..=target).rev() {
        if (wave[s / 64] & (1u64 << (s % 64))) != 0 {
            return total_sum - 2 * (s as i32);
        }
    }
    total_sum
}

fn main() {
    let start_time = SystemTime::now();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut w = Vec::new();
    while w.len() < n {
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();
        for word in line.split_whitespace() {
            let num: i32 = word.parse().unwrap();
            w.push(num);
        }
    }

    if n == 1 {
        println!("{}", w[0]);
        return;
    }

    let mut seed = start_time
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;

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

    let total_sum = sum1 + sum2;
    let mut best_ans = (sum1 - sum2).abs();

    let kk_ans = karmarkar_karp(&w);
    if kk_ans < best_ans {
        best_ans = kk_ans;
    }

    let mut best_sum1 = sum1;
    let mut best_sum2 = sum2;
    let mut best_picked = picked.clone();

    let min_possible = total_sum % 2;
    let mut temperature: f64 = 80.0;
    let mut restarts = 0;

    for _step in 0..10000000 {
        if best_ans <= min_possible {
            break;
        }
        if (_step & 4095) == 0 {
            if start_time.elapsed().unwrap().as_millis() > 800 {
                break;
            }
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

        let do_swap = (_step & 1) == 0 && picked[idx1] != picked[idx2];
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
        let new_diff = (new_sum1 - new_sum2).abs();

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

            if new_diff < best_ans {
                best_ans = new_diff;
                best_sum1 = sum1;
                best_sum2 = sum2;
                for i in 0..n {
                    best_picked[i] = picked[i];
                }
            }
        }

        temperature *= 0.9998;
        if temperature < 0.05 {
            restarts += 1;

            if restarts == 2 && best_ans > min_possible {
                let tunnel_ans = quantum_tunnel(&w, total_sum);
                if tunnel_ans < best_ans {
                    best_ans = tunnel_ans;
                }
                break;
            }

            sum1 = best_sum1;
            sum2 = best_sum2;
            for i in 0..n {
                picked[i] = best_picked[i];
            }

            for _k in 0..5 {
                seed = rand(seed);
                let id = (seed as usize) % n;
                if picked[id] == 1 {
                    sum1 -= w[id];
                    sum2 += w[id];
                    picked[id] = 2;
                } else {
                    sum1 += w[id];
                    sum2 -= w[id];
                    picked[id] = 1;
                }
            }
            temperature = 40.0;
        }
    }

    println!("{}", best_ans);
}
