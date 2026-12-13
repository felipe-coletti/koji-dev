// The same program as nbody.kj, in Rust.

use std::f64::consts::PI;

const SOLAR_MASS: f64 = 4.0 * PI * PI;
const DAYS_PER_YEAR: f64 = 365.24;

#[derive(Clone, Copy)]
struct Body {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    mass: f64,
}

fn planet(position: [f64; 3], velocity: [f64; 3], mass: f64) -> Body {
    Body {
        x: position[0],
        y: position[1],
        z: position[2],
        vx: velocity[0] * DAYS_PER_YEAR,
        vy: velocity[1] * DAYS_PER_YEAR,
        vz: velocity[2] * DAYS_PER_YEAR,
        mass: mass * SOLAR_MASS,
    }
}

fn advance(bodies: &mut [Body], dt: f64) {
    let count = bodies.len();

    for i in 0..count {
        for j in i + 1..count {
            let dx = bodies[i].x - bodies[j].x;
            let dy = bodies[i].y - bodies[j].y;
            let dz = bodies[i].z - bodies[j].z;
            let squared = dx * dx + dy * dy + dz * dz;
            let magnitude = dt / (squared * squared.sqrt());
            let mass_i = bodies[i].mass * magnitude;
            let mass_j = bodies[j].mass * magnitude;
            bodies[i].vx -= dx * mass_j;
            bodies[i].vy -= dy * mass_j;
            bodies[i].vz -= dz * mass_j;
            bodies[j].vx += dx * mass_i;
            bodies[j].vy += dy * mass_i;
            bodies[j].vz += dz * mass_i;
        }
    }

    for body in bodies.iter_mut() {
        body.x += dt * body.vx;
        body.y += dt * body.vy;
        body.z += dt * body.vz;
    }
}

fn energy(bodies: &[Body]) -> f64 {
    let mut total = 0.0;

    for (i, b) in bodies.iter().enumerate() {
        total += 0.5 * b.mass * (b.vx * b.vx + b.vy * b.vy + b.vz * b.vz);

        for other in &bodies[i + 1..] {
            let dx = b.x - other.x;
            let dy = b.y - other.y;
            let dz = b.z - other.z;
            total -= b.mass * other.mass / (dx * dx + dy * dy + dz * dz).sqrt();
        }
    }

    total
}

fn main() {
    let mut bodies = vec![
        Body {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            mass: SOLAR_MASS,
        },
        planet(
            [
                4.84143144246472090,
                -1.16032004402742839,
                -0.103622044471123109,
            ],
            [
                0.00166007664274403694,
                0.00769901118419740425,
                -0.0000690460016972063023,
            ],
            0.000954791938424326609,
        ),
        planet(
            [
                8.34336671824457987,
                4.12479856412430479,
                -0.403523417114321381,
            ],
            [
                -0.00276742510726862411,
                0.00499852801234917238,
                0.0000230417297573763929,
            ],
            0.000285885980666130812,
        ),
        planet(
            [
                12.8943695621391310,
                -15.1111514016986312,
                -0.223307578892655734,
            ],
            [
                0.00296460137564761618,
                0.00237847173959480950,
                -0.0000296589568540237556,
            ],
            0.0000436624404335156298,
        ),
        planet(
            [
                15.3796971148509165,
                -25.9193146099879641,
                0.179258772950371181,
            ],
            [
                0.00268067772490389322,
                0.00162824170038242295,
                -0.0000951592254519715870,
            ],
            0.0000515138902046611451,
        ),
    ];

    // The Sun moves against the planets, so that the system as a whole does not.
    let (mut px, mut py, mut pz) = (0.0, 0.0, 0.0);

    for b in &bodies {
        px += b.vx * b.mass;
        py += b.vy * b.mass;
        pz += b.vz * b.mass;
    }

    bodies[0].vx = -px / SOLAR_MASS;
    bodies[0].vy = -py / SOLAR_MASS;
    bodies[0].vz = -pz / SOLAR_MASS;

    let billion = 1000000000.0;
    println!("{}", (energy(&bodies) * billion) as i64);

    for _ in 0..10000000 {
        advance(&mut bodies, 0.01);
    }

    println!("{}", (energy(&bodies) * billion) as i64);
}
