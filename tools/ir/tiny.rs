// Independent integer oracle for a float with three exponent bits (bias 3)
// and three bits of precision. Values are integers in units of 1/16, so sums
// and products are exact integers in 1/256 units. No native FP or SMT here.
use std::env;

const SIGN: i32 = 32;
const INF: i32 = 28;
const NAN: i32 = 30;

fn units(magnitude: i32) -> i32 {
    match magnitude {
        0..=3 => magnitude,
        4..=27 => (4 + magnitude % 4) << (magnitude / 4 - 1),
        _ => panic!("nonfinite operand"),
    }
}

fn signed(x: i32) -> i32 {
    let m = units(x % SIGN);
    if x >= SIGN { -m } else { m }
}

fn reference(product: bool, mode: &str, a: i32, b: i32) -> i32 {
    let (x, y) = (a % SIGN, b % SIGN);
    let opposite = (a ^ b) & SIGN;
    if x > INF || y > INF {
        return NAN;
    }
    if x == INF || y == INF {
        if product {
            return if x == 0 || y == 0 {
                NAN
            } else {
                opposite | INF
            };
        }
        if x == y && opposite != 0 {
            return NAN;
        }
        return if x == INF { a } else { b };
    }
    let exact = if product {
        signed(a) * signed(b)
    } else {
        (signed(a) + signed(b)) * 16
    };
    if exact == 0 {
        return if product {
            opposite
        } else if a == b {
            a // two zeros of the same sign
        } else if mode == "downward" {
            SIGN
        } else {
            0
        };
    }
    let away = match mode {
        "upward" => exact > 0,
        "downward" => exact < 0,
        "towardzero" => false,
        _ => panic!("unknown mode"),
    };
    let sign = if exact < 0 { SIGN } else { 0 };
    // Enumerate the neighboring representable magnitudes, including
    // subnormal boundaries. Beyond the last one the next encoding is infinity.
    let magnitude = exact.abs();
    for i in 0..INF {
        let candidate = units(i) * 16;
        if candidate == magnitude {
            return sign | i;
        }
        if candidate > magnitude {
            return sign | if away { i } else { i - 1 };
        }
    }
    sign | if away { INF } else { INF - 1 }
}

fn main() {
    let name = env::args().nth(1).expect("wrapper");
    let (operation, mode) = name.split_once('_').unwrap();
    let product = match operation {
        "product" => true,
        "sum" => false,
        _ => panic!("unknown operation"),
    };
    for a in 0..64 {
        for b in 0..64 {
            let bits = reference(product, mode, a, b);
            println!("{a:06b} {b:06b} {bits:06b}");
        }
    }
}
