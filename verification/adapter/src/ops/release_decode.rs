//! The decoder's accounting, as a pure operation: a sequence of `elements` elements of no
//! encoded size decoded through the production bounded decoder under the given container
//! and total limits. Production reads the elements out of a body that has no bytes for
//! them; the answer is the first limit it meets, or the items it charged.

use a2_base::decode::{DecodeBudget, DecodeLimits, LimitKind};
use a2_battle::pack::{LoadError, unframe_bounded};

use super::Op;
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

pub struct DecodeBudgetOp;

/// The string and depth limits of the release loader; only the two item limits vary.
const STRING_BYTES: usize = 64 * 1024 * 1024;
const DEPTH: usize = 128;

fn u64_of(v: &Json) -> Result<u64, ErrorCode> {
    let Json::Str(s) = v else { return Err(ErrorCode::WrongType) };
    let well_formed = s == "0" || (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0'));
    if !well_formed {
        return Err(ErrorCode::MalformedNumber);
    }
    s.parse().map_err(|_| ErrorCode::OutOfRange)
}

fn varint(mut n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}

impl Op for DecodeBudgetOp {
    const NAME: &'static str = "decode-budget";
    type Args = (u64, u64, u64);

    fn decode(args: &Json) -> Result<Self::Args, ErrorCode> {
        let Json::Obj(members) = args else { return Err(ErrorCode::WrongType) };
        keys_exact(members, &["elements", "max_container", "max_total"])?;
        Ok((u64_of(&members[0].1)?, u64_of(&members[1].1)?, u64_of(&members[2].1)?))
    }

    fn call(&(elements, container, total): &Self::Args) -> ResultClass {
        let (Ok(container), Ok(total)) = (usize::try_from(container), usize::try_from(total)) else {
            return ResultClass::Refused("limit-not-representable".to_string());
        };
        let mut bytes = b"TEST".to_vec();
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend(varint(elements));
        let mut budget = DecodeBudget::new(DecodeLimits {
            max_container_items: container,
            max_total_items: total,
            max_string_bytes: STRING_BYTES,
            max_depth: DEPTH,
        });
        match unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut budget) {
            Ok(_) => ResultClass::Applied(Json::Obj(vec![(
                "items".to_string(),
                Json::Str(budget.total_items().to_string()),
            )])),
            Err(LoadError::Limit(l)) => ResultClass::Refused(
                match l.kind {
                    LimitKind::ContainerItems => "container-items",
                    LimitKind::TotalItems => "total-items",
                    LimitKind::StringBytes => "string-bytes",
                    LimitKind::Depth => "depth",
                }
                .to_string(),
            ),
            Err(_) => ResultClass::Refused("decode".to_string()),
        }
    }

    fn panic_class(_message: &str) -> Option<&'static str> {
        None
    }

    fn encode_args(&(e, c, t): &Self::Args) -> String {
        format!("{{\"elements\":\"{e}\",\"max_container\":\"{c}\",\"max_total\":\"{t}\"}}")
    }
}
