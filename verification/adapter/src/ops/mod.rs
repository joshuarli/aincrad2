//! The operation registry: how a domain adds wire operations without touching shared code.
//!
//! A pure operation is a function of its arguments alone (the arithmetic helpers). It
//! implements [`Op`]: decode the argument object, call production, name the outcome.
//! Add the module under `ops/`, one `mod` line and one table line below, and the same
//! on the Lean side (`Aincrad/Oracle/Ops.lean`). Stateful domains implement
//! [`crate::driver::Driver`] instead and are listed in `DOMAINS`.
//!
//! This module decides nothing about what an operation means.

use std::any::Any;
use std::marker::PhantomData;
use std::panic::{self, AssertUnwindSafe};

use crate::driver::ErasedDriver;
use crate::wire::{ErrorCode, Json, ResultClass};

pub mod arith;
pub mod foundation;
pub mod info;
pub(crate) mod foundation_matrix;
pub mod observation_traces;
pub mod choice_privacy;
pub mod info_coverage;
pub mod info_content;
pub mod info_fields;
pub mod info_table;
pub mod battle;
pub mod battle_fight;
pub mod release;
pub mod release_corpus;
pub mod release_decode;
pub mod session;
pub mod session_restore;
pub mod settlement;
pub mod synthetic_counter;
pub mod time;
pub mod world;

/// The class an adapter reports for a panic whose message names none of the
/// operation's own contracts. The oracle never answers it, so it never agrees.
pub const UNCLASSIFIED: &str = "unclassified";

/// One pure operation: argument decoding, the production call, outcome classification.
pub trait Op: 'static {
    /// The wire name, kebab-case, unique across the table.
    const NAME: &'static str;
    type Args: Send;

    /// Decodes the argument object. The faults are the wire's: `unknown-key`, `missing-key`,
    /// `key-order`, `wrong-type`, `malformed-number`, `out-of-range`, in that order.
    fn decode(args: &Json) -> Result<Self::Args, ErrorCode>;

    /// Calls production and names what it returned. A panic is caught by the framework.
    fn call(args: &Self::Args) -> ResultClass;

    /// The class of the violated contract for a panic message, if the message names one.
    fn panic_class(message: &str) -> Option<&'static str>;

    /// The canonical argument object, which must decode back to the same arguments.
    fn encode_args(args: &Self::Args) -> String;
}

/// A decoded call, ready to run.
pub trait BoundOp {
    fn encode_args(&self) -> String;
    /// Runs production. A panic becomes an integrity failure carrying its class.
    fn execute(&self) -> ResultClass;
}

/// A registered pure operation, type-erased.
pub trait PureOp: Sync {
    fn name(&self) -> &'static str;
    fn bind(&self, body: &Json) -> Result<Box<dyn BoundOp>, ErrorCode>;
}

struct Bound<O: Op>(O::Args);

impl<O: Op> BoundOp for Bound<O> {
    fn encode_args(&self) -> String {
        O::encode_args(&self.0)
    }

    fn execute(&self) -> ResultClass {
        match panic::catch_unwind(AssertUnwindSafe(|| O::call(&self.0))) {
            Ok(r) => r,
            Err(payload) => {
                let message = panic_message(payload.as_ref());
                let class = O::panic_class(&message).unwrap_or(UNCLASSIFIED);
                ResultClass::IntegrityFailure(class.to_string())
            }
        }
    }
}

/// Table entry for an [`Op`].
pub struct Reg<O>(PhantomData<fn() -> O>);

impl<O: Op> Reg<O> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<O: Op> PureOp for Reg<O> {
    fn name(&self) -> &'static str {
        O::NAME
    }

    fn bind(&self, body: &Json) -> Result<Box<dyn BoundOp>, ErrorCode> {
        Ok(Box::new(Bound::<O>(O::decode(body)?)))
    }
}

/// Every pure operation the wire knows, in one table.
pub static PURE: &[&dyn PureOp] = &[
    &Reg::<arith::MulDiv>::new(),
    &Reg::<arith::MulDivWide>::new(),
    &Reg::<arith::TryMulDivWide>::new(),
    &Reg::<foundation::MulDivWideU64>::new(),
    &Reg::<foundation::CeilDiv>::new(),
    &Reg::<foundation::CeilDivU64>::new(),
    &Reg::<foundation::Scaled>::new(),
    &Reg::<foundation::Pm>::new(),
    &Reg::<foundation::Share>::new(),
    &Reg::<foundation::MulPm>::new(),
    &Reg::<foundation::Lerp>::new(),
    &Reg::<foundation::PermilleNew>::new(),
    &Reg::<foundation::SignedNew>::new(),
    &Reg::<foundation::PermilleDecode>::new(),
    &Reg::<foundation::SignedDecode>::new(),
    &Reg::<foundation::ScoreAdd>::new(),
    &Reg::<foundation::CurveEval>::new(),
    &Reg::<foundation::PlusMinutes>::new(),
    &Reg::<foundation::SimDay>::new(),
    &Reg::<foundation::SimMinuteOfDay>::new(),
    &Reg::<foundation::InstantNew>::new(),
    &Reg::<foundation::InstantDecode>::new(),
    &Reg::<foundation::InstantAddMillis>::new(),
    &Reg::<foundation::FixedVecTryFrom>::new(),
    &Reg::<foundation::FixedVecPushAll>::new(),
    &Reg::<foundation::FixedVecTryPush>::new(),
    &Reg::<foundation::Splitmix64>::new(),
    &Reg::<foundation::StreamKey>::new(),
    &Reg::<foundation::PcgSeedDraws>::new(),
    &Reg::<foundation::StreamDraws>::new(),
    &Reg::<foundation::StreamRange>::new(),
    &Reg::<foundation::StreamRoll>::new(),
    &Reg::<foundation::BattleStreamDraws>::new(),
    &Reg::<foundation::RngTagEntry>::new(),
    &Reg::<release_decode::DecodeBudgetOp>::new(),
];

/// Every stateful domain the wire knows, in one table.
pub static DOMAINS: &[&dyn ErasedDriver] =
    &[
        &synthetic_counter::CLEAN,
        &release::DOMAIN,
        &world::DRIVER,
        &time::DRIVER,
        &battle::CLEAN,
        &battle_fight::CLEAN,
    ];

pub fn find_domain(name: &str) -> Option<&'static dyn ErasedDriver> {
    DOMAINS.iter().copied().find(|d| d.name() == name)
}

pub fn find_pure(name: &str) -> Option<&'static dyn PureOp> {
    PURE.iter().copied().find(|o| o.name() == name)
}

/// The text of a panic payload; empty when the payload is neither `&str` nor `String`.
pub fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default()
}

/// Silences the default panic report: a caught panic is reported as a result, not as
/// stderr noise. Process-wide, called once at start.
pub fn install_quiet_panic_hook() {
    panic::set_hook(Box::new(|_| {}));
}
