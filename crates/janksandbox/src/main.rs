use std::{iter, time::Duration};

use jankhash::Hasher;

const fn thousand(n: usize) -> usize {
    n * 1000
}

const fn million(n: usize) -> usize {
    n * 1_000_000
}

const fn billion(n: usize) -> usize {
    n * 1_000_000_000
}

const fn num(billion: usize, million: usize, thousand: usize, rest: usize) -> usize {
    self::billion(billion) + self::million(million) + self::thousand(thousand) + rest
}

fn hashes_per_duration(duration: ::std::time::Duration, iterations: usize) -> usize {
    use ::std::time::{Instant, Duration};
    let mut total_count = 0;
    fn count_hashes_in(duration: Duration) -> usize {
        const KEY: &[u8] = b"bRf^2\"@>I\\shK%f{O/Lp~\\e(<)\\xMfDr?^X4W~+cc/{(sIAPpEN,Mf{h)sXG'(QX";
        let mut hasher = Hasher::new();
        let mut count = 0;
        let init_hash = hasher.oneshot(KEY, true);
        let start_time = Instant::now();
        let end_time = start_time + duration;
        while Instant::now() < end_time {
            let hash = hasher.oneshot(KEY, true);
            assert_eq!(hash, init_hash);
            count += 1;
        }
        count
    }
    for _ in 0..iterations {
        total_count += count_hashes_in(duration);
    }
    total_count / iterations
}

fn main() {
    println!("\x1b[4;58;2;255;0;0mTest\x1b[0m");
    let duration = Duration::from_micros(1);
    let per_1ms = hashes_per_duration(duration, 1000000);
    println!("Hashes per {duration:?}: {per_1ms}");
    return;
    // const ITERATIONS: usize = million(7) + thousand(751);
    // const KEY: &[u8] = b"This.is.a-really:long:key-that!!has/more/characters/although/that-doesn't,really matter.1251yuhashme0123456789012345678901234567";
    // const _KEY_LEN: usize = KEY.len();
    // let mut hasher = Hasher::new();
    // let init_hash = hasher.oneshot(KEY, true);
    // let start_time = ::std::time::Instant::now();
    // for _i in 0..ITERATIONS {
    //     let hash = hasher.oneshot(KEY, true);
    //     assert_eq!(hash, init_hash);
    // }
    // let elapsed = start_time.elapsed();
    // println!("Computed {ITERATIONS} hashes in {elapsed:.3?}");
}
