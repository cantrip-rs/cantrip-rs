//! "[Quality] offering" (CR 702.48a): "As an additional cost to cast this spell, you may sacrifice a [quality] permanent. If you
//! chose to pay the additional cost, this spell's total cost is reduced by the sacrificed permanent's mana cost, and you may cast
//! this spell any time you could cast an instant." The five Patrons of Betrayers of Kamigawa and Blast-Furnace Hellkite print it.
//!
//! A card with offering gives `optional(filter)` as its `optional_cost` and the two answers of the question that offers it as its
//! `labels`. It is the card's optional cost with `OptionalCost::flash` (as `flash_cost` is), so without the sacrifice the spell is
//! cast only when a creature spell could be. What is sacrificed is chosen as the cost is announced (CR 702.48b, 601.2b), its mana
//! cost comes off the total as that is determined (CR 601.2f), and it is sacrificed as the total cost is paid (CR 601.2h), after
//! the chance to activate mana abilities: one sacrificed for mana meanwhile leaves the cost unpaid, and the cast is taken back
//! (CR 734.1). The reduction is by type (CR 702.48c): generic mana reduces the generic mana, colored and colorless mana reduces
//! mana of the same type, and what is left over of those reduces the generic mana. The mana value stays the card's (CR 202.3).

use cantrip_api::pay::{chosen, Less, PayParts, PayRule};
use cantrip_api::*;

/// Offering's sacrifice (CR 702.48a): `chosen::SACRIFICE` of one permanent that passes the part's filter, the total coming down by
/// its mana cost (`PayRule::less_mana`). A permanent with no mana cost, as a land and most tokens are, takes nothing off
/// (CR 202.1b), and a token copy has the mana cost it copied (CR 707.2). What a ban forbids to sacrifice is no choice.
pub static OFFERING: PayRule = PayRule {
    less: Some(Less { by: |_, _, _| 0, fixed: true }),
    less_mana: Some(|q, _, sacrificed| sacrificed.iter().fold(ManaCost::ZERO, |sum, &id| sum.plus(&q.mana_cost(id)))),
    ..chosen::SACRIFICE
};

/// The optional cost of offering (CR 702.48a): a permanent that passes `filter` sacrificed for it. "Goblin offering" is
/// `optional(of_subtype::<{ lands::sub(Subtype::Goblin) }>)`, "Artifact offering" `optional(filters::artifact)`.
pub const fn optional(filter: ObjectFilter) -> OptionalCost {
    let cost = Cost { parts: PayParts::one_filtered(&OFFERING, 1, filter), ..Cost::NONE };
    OptionalCost { flash: true, ..OptionalCost::new(cost) }
}

/// "A [subtype] permanent", `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): any permanent of that subtype, a creature or not, the
/// word read as the spell's text has it now (CR 612.2). As a cost's "Sacrifice a [subtype]" it is Cabal Archon's Cleric.
pub fn of_subtype<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(crate::lands::word(q, asker.source, SUBTYPE))
}
