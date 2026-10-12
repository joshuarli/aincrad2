//! The worked example of a pure operation: the production fixed-point helpers. This is a
//! call-and-classify layer; the expected answer never appears here, only what the
//! production function did.

use a2_base::fixed::{mul_div, mul_div_wide, try_mul_div_wide};

use super::Op;
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact, parse_i64};

fn decode_abc(args: &Json) -> Result<(i64, i64, i64), ErrorCode> {
    let Json::Obj(members) = args else { return Err(ErrorCode::WrongType) };
    keys_exact(members, &["a", "b", "c"])?;
    let mut vals = [0i64; 3];
    for (slot, (_, v)) in vals.iter_mut().zip(members) {
        let Json::Str(s) = v else { return Err(ErrorCode::WrongType) };
        *slot = parse_i64(s)?;
    }
    Ok((vals[0], vals[1], vals[2]))
}

fn encode_abc((a, b, c): &(i64, i64, i64)) -> String {
    format!("{{\"a\":\"{a}\",\"b\":\"{b}\",\"c\":\"{c}\"}}")
}

fn value(v: i64) -> ResultClass {
    ResultClass::Applied(Json::Obj(vec![("value".to_string(), Json::Str(v.to_string()))]))
}

/// Names the production contract a panic message belongs to. The strings are the
/// assertion and `expect` messages of `a2_base::fixed`.
fn panic_class(message: &str) -> Option<&'static str> {
    if message.contains("divisor must be positive") {
        Some("divisor-not-positive")
    } else if message.contains("product overflows i64") {
        Some("product-overflow")
    } else if message.contains("quotient overflows i64") {
        Some("quotient-overflow")
    } else {
        None
    }
}

macro_rules! arith_op {
    ($ty:ident, $name:literal, |$a:ident, $b:ident, $c:ident| $call:expr) => {
        pub struct $ty;
        impl Op for $ty {
            const NAME: &'static str = $name;
            type Args = (i64, i64, i64);
            fn decode(args: &Json) -> Result<Self::Args, ErrorCode> {
                decode_abc(args)
            }
            fn call(&($a, $b, $c): &Self::Args) -> ResultClass {
                $call
            }
            fn panic_class(message: &str) -> Option<&'static str> {
                panic_class(message)
            }
            fn encode_args(args: &Self::Args) -> String {
                encode_abc(args)
            }
        }
    };
}

arith_op!(MulDiv, "mul-div", |a, b, c| value(mul_div(a, b, c)));
arith_op!(MulDivWide, "mul-div-wide", |a, b, c| value(mul_div_wide(a, b, c)));
arith_op!(TryMulDivWide, "try-mul-div-wide", |a, b, c| match try_mul_div_wide(a, b, c) {
    Ok(v) => value(v),
    Err(_) => ResultClass::Refused("quotient-overflow".to_string()),
});
