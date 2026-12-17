// The same program as fannkuch.kj, in Rust.

fn fannkuch(n: usize) -> (i64, i64) {
    let mut perm = vec![0; n];
    let mut perm1: Vec<usize> = (0..n).collect();
    let mut count = vec![0; n];
    let mut max_flips = 0;
    let mut checksum = 0;
    let mut perm_count = 0;
    let mut r = n;

    loop {
        while r != 1 {
            count[r - 1] = r;
            r -= 1;
        }

        perm.copy_from_slice(&perm1);
        let mut flips = 0;
        let mut k = perm[0];

        while k != 0 {
            perm[..=k].reverse();
            flips += 1;
            k = perm[0];
        }

        if flips > max_flips {
            max_flips = flips;
        }

        checksum += if perm_count % 2 == 0 { flips } else { -flips };

        // The next permutation: rotates the first r + 1 items while their counter runs out.
        loop {
            if r == n {
                return (checksum, max_flips);
            }

            perm1[..=r].rotate_left(1);
            count[r] -= 1;

            if count[r] > 0 {
                break;
            }

            r += 1;
        }

        perm_count += 1;
    }
}

fn main() {
    let (checksum, flips) = fannkuch(10);
    println!("{}", checksum);
    println!("flips: {}", flips);
}
