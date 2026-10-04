//! Names of the Rust functions content may reference (consideration inputs,
//! selectors, conditions, requirements, resolvers, truth functions, storylet
//! predicates). Cardinal validates content against these lists; the simulation
//! resolves names to function pointers when a pack is loaded
//! (`docs/mvp/content-cardinal.md` §4).
//!
//! Each list is sorted; tests enforce it.

pub const INPUTS: &[&str] = &[];
pub const SELECTORS: &[&str] = &[];
pub const CONDITIONS: &[&str] = &[];
pub const REQUIRES: &[&str] = &[];
pub const RESOLVERS: &[&str] = &[];
pub const TRUTHS: &[&str] = &[];
pub const PREDICATES: &[&str] = &[];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registries_are_sorted_and_unique() {
        for list in [
            INPUTS, SELECTORS, CONDITIONS, REQUIRES, RESOLVERS, TRUTHS, PREDICATES,
        ] {
            assert!(list.windows(2).all(|w| w[0] < w[1]));
        }
    }
}
