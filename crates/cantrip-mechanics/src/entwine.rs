//! Entwine [cost] (CR 702.42a): "You may choose all modes of this spell instead of just the number specified. If you do, you pay an
//! additional [cost]." An optional additional cost, announced with the modes (CR 601.2b) because it decides how many of them are
//! chosen: a card with entwine gives `cost(..)` as its `optional_cost` and makes its `modal` with `modal(..)`. Paying it is offered
//! only while every mode can be chosen (CR 700.2a: each has the targets it needs) and the part of the cost that is not mana can be
//! paid; its mana goes into the total with the rest (CR 601.2f), so a reduction comes off the whole once. When the spell resolves
//! the modes are followed in the order printed (CR 702.42b), and a copy of an entwined spell has every mode too (CR 707.10).
//!
//! The card's `labels` are the two answers, not entwined first: "Cast without entwine (choose one)", "Entwine {2} (choose both)".
//! Barbed Lightning and Tooth and Nail entwine with mana, Solar Tide by sacrificing lands; Kaya's Guile chooses two modes or all four.

use cantrip_api::*;

/// "Choose one \u{2014}" of an entwine card: one of `modes`, or all of them when its entwine cost is paid (CR 702.42a). A card that
/// says "choose two" adds `.choose(2, 2)`: Kaya's Guile.
pub const fn modal(modes: &'static [ModeDef]) -> ModalDef {
    let all = modes.len() as u8;
    cantrip_api::modes(modes).when_paid(all, all)
}

/// The entwine cost (CR 702.42a), the card's `optional_cost`: mana (Barbed Lightning's {2}) or something else (Solar Tide's "Sacrifice
/// two lands").
pub const fn cost(cost: Cost) -> OptionalCost {
    OptionalCost::new(cost)
}
