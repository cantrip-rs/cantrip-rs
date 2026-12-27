//! Cycling's "Discard this card" (CR 702.29a): the part of a cycling or typecycling ability's cost that discards its card, which
//! is cycling it (CR 702.29c-f) - the discard and `Event::Cycled` in one batch (`Game::cycle`). The abilities are
//! `triggers::cycling` and `typecycling`'s.

use cantrip_api::pay::{source, PayRule};
use cantrip_api::*;

/// "Discard this card" of a cycling ability: `pay::source::DISCARD`, the discard cycling its card.
pub static DISCARD: PayRule = PayRule {
    pay: |g, p, given| {
        for &card in given {
            g.cycle(p.payer(), card);
        }
        Ok(Some(given.to_vec()))
    },
    ..source::DISCARD
};

/// A cycling ability's cost: `mana`, and discarding this card (CR 702.29a).
pub const fn cost(mana: ManaCost) -> Cost {
    Cost::mana(mana).and(part(&DISCARD, 1))
}

/// "A card with a cycling ability" (CR 702.29a, 702.29f: typecycling is one): the abilities the card has
/// where it is, so none while an effect has it lose them (Yixlid Jailer, CR 613.1f).
/// Spellpyre Phoenix prints it of an instant or sorcery card, Sacred Excavation, Rooting Moloch and Zenith Flare of others.
pub fn has_cycling(q: &dyn Query, card: ObjectId) -> bool {
    q.chars(card).abilities().any(|a| q.activated_ability(a).is_some_and(|def| def.cycling))
}

/// `has_cycling` as a static ability asks it, while the layers are applied (CR 613.1f): the abilities the layers before its own leave the
/// card. "This creature gets +1/+0 for each card with cycling in your graveyard" (Vile Manifestation) reads it in layer 7c.
pub fn has_cycling_in_layers(view: &dyn LayerQuery, card: ObjectId) -> bool {
    view.chars(card).abilities().any(|a| matches!(view.cards().ability(a), AbilityDef::Activated(def) if def.cycling))
}
