//! The built `a2-cardinal`'s help: the complete reference with the owned-tool footer once at its
//! end, offline on every command, a bare invocation that prints it, and usage errors that exit 2.
use a2_help::contract::{Spec, assert_help_contract};

#[test]
fn the_built_help_meets_the_contract() {
    assert_help_contract(&Spec {
        bin: env!("CARGO_BIN_EXE_a2-cardinal"),
        tool: "a2-cardinal",
        maintainer: "Maintained by Joshua Li: https://github.com/joshuarli/aincrad2",
        bare_prints_help: true,
        single: false,
    });
}
