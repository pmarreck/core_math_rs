use crate::rounding::{Downward, Rounding, RoundingMode, TowardZero, Upward};

/// The double-double helpers of the accurate paths (`exact.rs`) round each of
/// their operations in the mode: against the same formulas evaluated with the
/// integer reference at each step, on operands where the modes differ at
/// almost every step. A helper with one plain operation fails.
fn the_helpers_round_each_operation<R: Rounding>(seed: u64) {
    use super::{adddd, horner, muldd_acc, mulddd};
    use crate::rounding::tests::{Rng as RefRng, dd_operand, xadd, xfma, xmul};
    let mode = R::MODE;
    let mut rng = RefRng(seed);
    let mut checked = 0;
    for _ in 0..50_000 {
        let ((xh, xl), (ch, cl)) = (dd_operand(&mut rng), dd_operand(&mut rng));
        // adddd: twosum(xh, ch) + (xl + cl)
        let add_dd = || {
            let s = xadd(xh, ch, mode)?;
            let ap = xadd(s, -ch, mode)?;
            let bp = xadd(s, -ap, mode)?;
            let t = xadd(xadd(xh, -ap, mode)?, xadd(ch, -bp, mode)?, mode)?;
            Some((s, xadd(t, xadd(xl, cl, mode)?, mode)?))
        };
        // muldd_acc: the product, then fasttwosum
        let mul_acc = || {
            let ahhh = xmul(ch, xh, mode)?;
            let low = xadd(
                xfma(ch, xh, -ahhh, mode)?,
                xadd(xmul(cl, xh, mode)?, xmul(ch, xl, mode)?, mode)?,
                mode,
            )?;
            let s = xadd(ahhh, low, mode)?;
            let z = xadd(s, -ahhh, mode)?;
            Some((s, xadd(low, -z, mode)?))
        };
        let mul_d = || {
            let ahhh = xmul(ch, xh, mode)?;
            let ahhl = xadd(xfma(ch, xh, -ahhh, mode)?, xmul(ch, xl, mode)?, mode)?;
            let c = xadd(ahhh, ahhl, mode)?;
            Some((c, xadd(xadd(ahhh, -c, mode)?, ahhl, mode)?))
        };
        let poly = || {
            let p = xadd(cl, xmul(xh, ch, mode)?, mode)?;
            xadd(xl, xmul(xh, p, mode)?, mode)
        };
        if let Some((s, l)) = add_dd() {
            let got = adddd::<R>(xh, xl, ch, cl);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "adddd"
            );
            checked += 1;
        }
        if let Some((s, l)) = mul_acc() {
            let got = muldd_acc::<R>(xh, xl, ch, cl);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "muldd_acc"
            );
            checked += 1;
        }
        if let Some((s, l)) = mul_d() {
            let got = mulddd::<R>(xh, xl, ch);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (s.to_bits(), l.to_bits()),
                "mulddd"
            );
            checked += 1;
        }
        if let Some(p) = poly() {
            assert_eq!(
                horner::<R>(xh, &[xl, cl, ch]).to_bits(),
                p.to_bits(),
                "horner"
            );
            checked += 1;
        }
    }
    assert!(checked > 100_000, "{checked}");
}

#[test]
fn the_helpers_round_each_operation_upward() {
    the_helpers_round_each_operation::<Upward>(81);
}

#[test]
fn the_helpers_round_each_operation_downward() {
    the_helpers_round_each_operation::<Downward>(82);
}

#[test]
fn the_helpers_round_each_operation_toward_zero() {
    the_helpers_round_each_operation::<TowardZero>(83);
}

/// `muldd_acc` of the C with the integer reference at each step, then
/// normalized by a `fasttwosum`.
fn reference_muldd_acc(
    mode: RoundingMode,
    (xh, xl): (f64, f64),
    (ch, cl): (f64, f64),
) -> Option<(f64, f64)> {
    use crate::rounding::tests::{xadd, xfma, xmul};
    let ahhh = xmul(ch, xh, mode)?;
    let low = xadd(
        xfma(ch, xh, -ahhh, mode)?,
        xadd(xmul(cl, xh, mode)?, xmul(ch, xl, mode)?, mode)?,
        mode,
    )?;
    let s = xadd(ahhh, low, mode)?;
    let z = xadd(s, -ahhh, mode)?;
    Some((s, xadd(low, -z, mode)?))
}

/// `fasttwosum` of the C with the integer reference at each step.
fn reference_fasttwosum(mode: RoundingMode, x: f64, y: f64) -> Option<(f64, f64)> {
    use crate::rounding::tests::xadd;
    let s = xadd(x, y, mode)?;
    let z = xadd(s, -x, mode)?;
    Some((s, xadd(y, -z, mode)?))
}

/// `polydd` of two coefficients (the loop runs once), against the integer
/// reference: a `fasttwosum` of the last coefficient and `l`, a product, and
/// a `fasttwosum` with the first coefficient.
fn the_polynomial_rounds_each_operation<R: Rounding>(seed: u64) {
    use super::polydd;
    use crate::rounding::tests::{Rng as RefRng, dd_operand, xadd};
    let mode = R::MODE;
    let mut rng = RefRng(seed);
    let mut checked = 0;
    for _ in 0..50_000 {
        let (x, c1, c0) = (
            dd_operand(&mut rng),
            dd_operand(&mut rng),
            dd_operand(&mut rng),
        );
        let l = dd_operand(&mut rng).1;
        let reference = || {
            let (s, e) = reference_fasttwosum(mode, c1.0, l)?;
            let cl = xadd(e, c1.1, mode)?;
            let (mh, ml) = reference_muldd_acc(mode, x, (s, cl))?;
            let (t, tl) = reference_fasttwosum(mode, c0.0, mh)?;
            Some((t, xadd(ml, xadd(tl, c0.1, mode)?, mode)?))
        };
        if let Some((h, low)) = reference() {
            let got = polydd::<R>(x.0, x.1, &[[c0.0, c0.1], [c1.0, c1.1]], l);
            assert_eq!(
                (got.0.to_bits(), got.1.to_bits()),
                (h.to_bits(), low.to_bits()),
                "polydd"
            );
            checked += 1;
        }
    }
    assert!(checked > 5_000, "{checked}");
}

#[test]
fn the_polynomial_rounds_each_operation_upward() {
    the_polynomial_rounds_each_operation::<Upward>(91);
}

#[test]
fn the_polynomial_rounds_each_operation_downward() {
    the_polynomial_rounds_each_operation::<Downward>(92);
}

#[test]
fn the_polynomial_rounds_each_operation_toward_zero() {
    the_polynomial_rounds_each_operation::<TowardZero>(93);
}
