//! Result statuses. A status is never inferred from the absence of a failure: `Pass` is
//! only produced by a check that ran and agreed.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// The check ran and the sides agreed.
    Pass,
    /// The check ran and found a disagreement, a protocol failure, a crash or missing output.
    Fail,
    /// The check was not executed.
    NotRun,
    /// The check could not reach a verdict: a timeout, an exhausted budget, an unexecuted tail.
    Inconclusive,
    /// A side does not state the feature. It never agrees with a refusal.
    Unsupported,
    /// The requirement does not apply to its subject.
    #[allow(dead_code)] // set by requirement checks of the domain lanes
    NotApplicable,
}

impl Status {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::NotRun => "not-run",
            Self::Inconclusive => "inconclusive",
            Self::Unsupported => "unsupported",
            Self::NotApplicable => "not-applicable",
        }
    }

    /// Order of precedence when requirements are combined: the worst status wins.
    const fn severity(self) -> u8 {
        match self {
            Self::Fail => 5,
            Self::Inconclusive => 4,
            Self::Unsupported => 3,
            Self::NotRun => 2,
            Self::NotApplicable => 1,
            Self::Pass => 0,
        }
    }
}

/// `Pass` only when at least one requirement was requested and every one is `Pass`. An
/// empty request is `NotRun`: nothing was shown.
pub fn aggregate(requested: impl IntoIterator<Item = Status>) -> Status {
    let mut worst: Option<Status> = None;
    for s in requested {
        worst = Some(match worst {
            Some(w) if w.severity() >= s.severity() => w,
            _ => s,
        });
    }
    worst.unwrap_or(Status::NotRun)
}

/// Exit code of a run: zero only for `Pass`.
pub fn exit_code(s: Status) -> u8 {
    u8::from(s != Status::Pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate_is_pass_only_when_every_requirement_passes() {
        use Status::*;
        assert_eq!(aggregate([Pass, Pass]), Pass);
        for other in [Fail, NotRun, Inconclusive, Unsupported, NotApplicable] {
            assert_eq!(aggregate([Pass, other, Pass]), other);
        }
        assert_eq!(aggregate([Unsupported, Fail, Inconclusive]), Fail);
        assert_eq!(aggregate([Unsupported, Inconclusive]), Inconclusive);
        assert_eq!(aggregate([]), NotRun);
        assert_eq!(exit_code(Pass), 0);
        assert_eq!(exit_code(NotRun), 1);
    }
}
