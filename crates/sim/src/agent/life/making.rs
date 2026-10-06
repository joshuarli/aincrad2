//! What making would have a person do now. Each half says what it would have done: what
//! the world is made of and what is known about making it, and the making itself.

use a2_content::Content;
use super::Candidate;
use crate::agent::Deliberation;

mod materials;
pub(in crate::agent) use materials::{book_worth, could_hunt, lesson_value, loan_value};

pub(super) fn candidates(view:&Deliberation,content:&Content)->Vec<Candidate> {materials::candidates(view,content)}
