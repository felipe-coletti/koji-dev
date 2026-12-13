// The same program as spectralnorm.kj, in Rust.

fn entry(i: usize, j: usize) -> f64 {
    1.0 / ((i + j) * (i + j + 1) / 2 + i + 1) as f64
}

fn times(v: &[f64]) -> Vec<f64> {
    (0..v.len())
        .map(|i| (0..v.len()).map(|j| entry(i, j) * v[j]).sum())
        .collect()
}

fn times_transposed(v: &[f64]) -> Vec<f64> {
    (0..v.len())
        .map(|i| (0..v.len()).map(|j| entry(j, i) * v[j]).sum())
        .collect()
}

fn main() {
    let n = 2000;
    let mut u = vec![1.0; n];
    let mut v = Vec::new();

    for _ in 0..10 {
        v = times_transposed(&times(&u));
        u = times_transposed(&times(&v));
    }

    let mut vbv = 0.0;
    let mut vv = 0.0;

    for i in 0..n {
        vbv += u[i] * v[i];
        vv += v[i] * v[i];
    }

    println!("{}", ((vbv / vv).sqrt() * 1000000000.0) as i64);
}
