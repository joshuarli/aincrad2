//! A house's dealings beyond the meals it sells.
//!
//! **Wants.** A keeper asks a gatherer for an ingredient no shop sells by an *order*: an
//! exchange agreed before the thing exists, which may await a gathered ingredient (a fish, a
//! find, game, produce) the gatherer does not hold yet, and is met when it settles by that
//! kind at the grade asked or better (`World::order_goods`). Nothing here keeps state of its
//! own for it: the commitment is the want, and it is told `ingredient-brought` when it is
//! brought and paid for.

#[cfg(test)]
mod tests;
