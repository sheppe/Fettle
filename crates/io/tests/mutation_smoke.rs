// SPDX-License-Identifier: MIT
//! Deterministic mutation smoke test for all four parsers (STL, OBJ, PLY,
//! 3MF). Used as the fast CI stand-in for libFuzzer: every parser must return
//! Ok or Err on arbitrary corrupted bytes — never panic, hang, or allocate
//! without bound.

use fettle_geom::Vec3;
use fettle_geom::shapes::box_mesh;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn mutate(base: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut data = base.to_vec();
    let op = rng.below(6);
    match op {
        0 if !data.is_empty() => {
            let pos = rng.below(data.len());
            data[pos] ^= 1 << rng.below(8);
        }
        1 if data.len() > 2 => {
            let cut = rng.below(data.len());
            data.truncate(cut);
        }
        2 => {
            let pos = rng.below(data.len() + 1);
            let b = rng.next() as u8;
            data.insert(pos, b);
        }
        3 if !data.is_empty() => {
            let pos = rng.below(data.len());
            let n = 1 + rng.below(16).min(data.len() - pos - 1);
            for i in 0..n {
                data[pos + i] = rng.next() as u8;
            }
        }
        4 => {
            for _ in 0..1 + rng.below(32) {
                data.push(rng.next() as u8);
            }
        }
        _ => {
            // splice a repeated chunk
            if data.len() > 8 {
                let a = rng.below(data.len() - 4);
                let b = (a + 4).min(data.len());
                let chunk = data[a..b].to_vec();
                for _ in 0..rng.below(4) {
                    data.extend_from_slice(&chunk);
                }
            }
        }
    }
    data
}

#[test]
fn parsers_survive_deterministic_mutations() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let stl_bin = fettle_io::stl::write_binary(&mesh);
    let stl_ascii = fettle_io::stl::write_ascii(&mesh).into_bytes();
    let obj = fettle_io::obj::write(&mesh).into_bytes();
    let colors: Vec<[u8; 4]> = (0..mesh.positions.len())
        .map(|i| [i as u8 * 10, 100, 200, 255])
        .collect();
    let ply_ascii = fettle_io::ply::write_ascii(&mesh, Some(&colors)).into_bytes();
    let ply_bin = fettle_io::ply::write_binary(&mesh, Some(&colors), false);
    let three_mf = fettle_io::threemf::write(&mesh, Some(&colors)).unwrap();

    let mut rng = Rng(0x5EED_1234_ABCD_9876);

    for _ in 0..400 {
        let d = mutate(&stl_bin, &mut rng);
        let _ = fettle_io::stl::read_ex(&d);
    }
    for _ in 0..300 {
        let d = mutate(&stl_ascii, &mut rng);
        let _ = fettle_io::stl::read_ex(&d);
    }
    for _ in 0..300 {
        let d = mutate(&obj, &mut rng);
        let _ = fettle_io::obj::read(&d);
    }
    for _ in 0..300 {
        let d = mutate(&ply_ascii, &mut rng);
        let _ = fettle_io::ply::read_ex(&d);
    }
    for _ in 0..300 {
        let d = mutate(&ply_bin, &mut rng);
        let _ = fettle_io::ply::read_ex(&d);
    }
    for _ in 0..300 {
        let d = mutate(&three_mf, &mut rng);
        let _ = fettle_io::threemf::read_ex(&d, &fettle_io::threemf::ThreeMfLimits::default());
    }
    // Pure garbage for every parser
    for _ in 0..200 {
        let len = rng.below(512);
        let garbage: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        let _ = fettle_io::stl::read_ex(&garbage);
        let _ = fettle_io::obj::read(&garbage);
        let _ = fettle_io::ply::read_ex(&garbage);
        let _ =
            fettle_io::threemf::read_ex(&garbage, &fettle_io::threemf::ThreeMfLimits::default());
    }
}
