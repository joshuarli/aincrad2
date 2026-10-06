//! What the larder would have a person do now.

use a2_content::Content;
use super::Candidate;
use crate::agent::Deliberation;

pub(super) fn candidates(_view: &Deliberation, _content: &Content) -> Vec<Candidate> { Vec::new() }
