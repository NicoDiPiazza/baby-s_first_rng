use std::time::{SystemTime, UNIX_EPOCH};


/*
fn my_pow(n_times: i64) -> f64{
    let mut total: i32 = 1;

    for _i in 1..=n_times{
        total = total * 10;
    };

    total = total * 10;
    
    return total as f64
}

*/



pub fn gen_rand(seed: f64) -> f64{
    // using linear congruential generator (LCG)
    // (A * Xn + c) % m
    // seed input should be 0 < seed < 1000
    let a: f64 = 1103.515245; // suggested number from web
    let c: f64 = 12345.678; // suggested number from web
    let m: f64 = 1922.2085; // song names

    let start = SystemTime::now();
    let seed = start.duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_micros();

    return (((a * (seed as f64)) + c) % m) / m
    
}

/*
first try
let cubed_num: f64 = seed * seed * seed;

//let log_cubed_num: f64 = cubed_num.log10();

let total: f64 = f64::sin(cubed_num * 5.5 as f64);

return total */