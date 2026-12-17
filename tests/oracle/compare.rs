//! The comparison of each port with the C, bit for bit, in the hardware
//! rounding mode of the C when the port takes one.

use super::adjudicate::{
    Verdict, judge, mode_index, reference as mpfr_reference_all, require_recorded,
};
use super::cases::case_named;
use super::giveup::{continues, mpfr_reference, mpfr_results};
use super::inputs::Inputs;
use super::run::{
    BAILED, distinct_inputs, environment, hex_float, is_nan, nan_rule, oracle_slot,
    run_oracle_words, same,
};
use super::{Case, Port};
use core_math_rs::HARDWARE_FMA;
use std::collections::HashMap;

pub fn compare(case: &Case) {
    compare_in(case, None);
}

/// Compares the function `name` with the rounding mode as a type (`port`, as
/// the registry of tests/support/functions.rs builds it for the mode) with the
/// C run under `fesetround` of `mode`, on the inputs of its case.
pub fn run_mode(name: &str, mode: &str, port: Port) {
    let case = case_named(name);
    assert_eq!(
        port.arity(),
        case.port.arity(),
        "the registered function {name} and its case take different numbers of arguments"
    );
    compare_in(&Case { port, ..*case }, Some(mode));
}

/// Compares the port with the C, which runs in the hardware rounding mode
/// `mode` (`nearest`, `upward`, `downward` or `towardzero`) when there is one,
/// and otherwise as it starts (to nearest).
pub fn compare_in(case: &Case, mode: Option<&str>) {
    let _slot = oracle_slot();
    let oracle = environment("CORE_MATH_ORACLE");
    let stride = case.port.arity();
    // The results of a call (a function with two results has two, compared
    // one by one).
    let outputs = case.port.outputs();
    let Inputs {
        all: inputs,
        worst,
        special,
        random,
    } = Inputs::build(case, &oracle);
    let expected = match mode {
        None => run_oracle_words(&oracle, &["eval", case.name], &inputs),
        Some(mode) => run_oracle_words(&oracle, &["evalm", mode, case.name], &inputs),
    };
    // MPFR's result, in the mode, for the inputs the C gave up on.
    let reference = if mpfr_reference(case.name) {
        mpfr_results(&inputs, &expected, mode_index(mode.unwrap_or("nearest")))
    } else {
        HashMap::new()
    };
    // The C finishing the conversion it gave up on, where it can (`continues`).
    let continued = (mode.is_none() && continues(case.name)).then(|| {
        let oracle = environment("CORE_MATH_CONTINUE_ORACLE");
        run_oracle_words(&oracle, &["eval", case.name], &inputs)
    });
    assert_eq!(
        expected.len() * stride,
        inputs.len() * outputs,
        "the oracle answered a different count"
    );

    let mut mismatches = Vec::new();
    let mut count = 0usize;
    let mut mismatch = |line: String| {
        count += 1;
        if mismatches.len() < 10 {
            mismatches.push(line);
        }
    };
    let arguments = |k: usize| -> String {
        inputs[(k / outputs) * stride..(k / outputs + 1) * stride]
            .iter()
            .map(|bits| format!("{bits:#018x}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut aborts = 0usize;
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    // The inputs where the port is not the C: (index, port, C, input), held
    // to MPFR after the loop.
    let mut differing: Vec<(usize, u64, u64)> = Vec::new();
    for (k, &want) in expected.iter().enumerate() {
        let input = k / outputs;
        let x = f64::from_bits(inputs[input * stride]);
        let y = || f64::from_bits(inputs[input * stride + 1]);
        // BAILED where the port reports an unproven rounding, as the oracle
        // writes it where the C gives up.
        // With it, the values the port returned (the total form's too), for
        // the NaN rule.
        let (got, returned) = match case.port {
            Port::One(port) => {
                let got = port(x).to_bits();
                (got, [Some(got), None])
            }
            Port::Two(port) => {
                let got = port(x, y()).to_bits();
                (got, [Some(got), None])
            }
            Port::Pair(port) => {
                let (sine, cosine) = port(x);
                let got = (if k % outputs == 0 { sine } else { cosine }).to_bits();
                (got, [Some(got), None])
            }
            Port::TryTwo(fallible, total) => {
                let (got, value) = match fallible(x, y()) {
                    Ok(value) => (value.to_bits(), value.to_bits()),
                    Err(error) => (BAILED, error.approximation().to_bits()),
                };
                let total = total(x, y()).to_bits();
                if !same(total, value) {
                    mismatch(format!(
                        "TOTAL FORM {}: x={} total={total:#018x} fallible={value:#018x}",
                        case.name,
                        arguments(k)
                    ));
                }
                (got, [Some(value), Some(total)])
            }
        };
        for result in returned.into_iter().flatten() {
            if let Some(required) = nan_rule(&inputs[input * stride..(input + 1) * stride], result)
            {
                mismatch(format!(
                    "NAN BITS {}: x={} port={result:#018x} the rule's={required:#018x}",
                    case.name,
                    arguments(k)
                ));
            }
        }
        if want == BAILED {
            // The C gave up on this input (see oracle.c): the port must
            // report it where the C gives up, and nowhere else, unless
            // MPFR's result is the reference, which it must return.
            aborts += 1;
            let group = if input < worst / stride {
                "worst"
            } else if input < (worst + special) / stride {
                "special"
            } else {
                "random"
            };
            let args: Vec<String> = inputs[input * stride..(input + 1) * stride]
                .iter()
                .map(|&bits| hex_float(bits))
                .collect();
            println!("oracle-abort {} {group} {}", case.name, args.join(","));
        }
        // A NaN is equal to every NaN; digest it as one.
        let canonical = if is_nan(got) {
            0x7ff8_0000_0000_0000
        } else {
            got
        };
        // Where the C gives up the digest takes BAILED (a NaN, so digested as
        // one), as it did when the port reported those inputs, so that it
        // stays comparable with earlier runs: MPFR's reference holds the
        // port's result there.
        let digested = if want == BAILED {
            0x7ff8_0000_0000_0000
        } else {
            canonical
        };
        digest = (digest ^ digested).wrapping_mul(0x0000_0100_0000_01b3);
        let target = reference.get(&k).copied().unwrap_or(want);
        // BAILED is a NaN, but only BAILED matches it.
        let differs = if target == BAILED || got == BAILED {
            got != target
        } else {
            !same(got, target)
        };
        if differs && got == BAILED && target != BAILED {
            let source = if reference.contains_key(&k) {
                "MPFR"
            } else {
                "CORE-MATH"
            };
            mismatch(format!(
                "UNPROVEN {}: x={} the port gives up where {source} rounds to {target:#018x}",
                case.name,
                arguments(k)
            ));
        } else if differs && target == want {
            differing.push((k, got, want));
        } else if differs {
            mismatch(format!(
                "MISMATCH {}: x={} port={got:#018x} CORE-MATH={want:#018x} reference={target:#018x}",
                case.name,
                arguments(k)
            ));
        }
    }
    // MPFR decides each difference: the port's result must be the correctly
    // rounded one, and the C's not.
    let mut c_wrong_result = 0usize;
    let inputs_of: Vec<Vec<u64>> = differing
        .iter()
        .map(|&(k, _, _)| inputs[(k / outputs) * stride..(k / outputs + 1) * stride].to_vec())
        .collect();
    let adjudicated = mpfr_reference_all(case.name, &inputs_of);
    let column = mode_index(mode.unwrap_or("nearest"));
    for (n, &(k, got, want)) in differing.iter().enumerate() {
        let correct = adjudicated.as_ref().map(|all| all[n][column]);
        match judge((got, 0), (want, 0), correct.map(|(result, _)| (result, 0))) {
            Verdict::CIsWrong { .. } => c_wrong_result += 1,
            Verdict::Unconfirmed => mismatch(format!(
                "UNCONFIRMED {}: x={} port={got:#018x} CORE-MATH={want:#018x} MPFR={}",
                case.name,
                arguments(k),
                correct.map_or("not available".to_string(), |(c, _)| format!("{c:#018x}"))
            )),
        }
    }
    // The C finishing its conversion where it gave up agrees with the oracle
    // everywhere else; where it gave up, count its approximations that MPFR's
    // correctly rounded result does not equal (a conversion that cannot tell
    // which side of a midpoint the value is on may be off by one).
    let mut continuing_differs = 0usize;
    if let Some(continued) = &continued {
        assert_eq!(
            continued.len(),
            expected.len(),
            "the continuing oracle answered a different count"
        );
        for (k, (&finished, &want)) in continued.iter().zip(&expected).enumerate() {
            if want != BAILED && !same(finished, want) {
                mismatch(format!(
                    "CONTINUING C {}: x={} continuing={finished:#018x} CORE-MATH={want:#018x}",
                    case.name,
                    arguments(k)
                ));
            }
        }
        for (&k, &correct) in &reference {
            continuing_differs += usize::from(!same(continued[k], correct));
        }
    }
    let label = match mode {
        None => format!("oracle-compare {}", case.name),
        Some(mode) => format!("oracle-compare-rounding {} mode={mode}", case.name),
    };
    println!(
        "{label} hardware_fma={HARDWARE_FMA} worst_cases={} special={} random={} total={} distinct={} mismatches={count} aborts={aborts} mpfr_checked={} continuing_differs={continuing_differs} c_wrong_result={c_wrong_result} digest={digest:016x}",
        worst / stride,
        special / stride,
        random / stride,
        expected.len() / outputs,
        distinct_inputs(&inputs, stride),
        reference.len()
    );
    assert!(
        count == 0,
        "{count} of {} results differ from CORE-MATH's:\n{}",
        expected.len(),
        mismatches.join("\n")
    );
    require_recorded(
        case.name,
        "rounding",
        mode.unwrap_or("nearest"),
        &[("c_wrong_result".to_string(), c_wrong_result)],
    );
}
