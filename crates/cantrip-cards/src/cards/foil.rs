use cantrip_api::pay::{chosen::DISCARD, PayPart, PayParts, PayRule, Slot, Take};
use cantrip_api::select::{Count, Selection};
use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Discard an Island card and another card" (CR 118.9, 118.3, 701.9a): one discard of two cards, so that "whenever you discard
/// one or more cards" sees both at once. One is a card with the subtype Island, the word read through this spell's text (CR 612.2),
/// the other any card but that one and this. Only the Island card pays for a characteristic of it (CR 701.9c).
static AN_ISLAND_CARD_AND_ANOTHER: PayRule = PayRule {
    takes: |q, p| {
        let from = p.hand(q);
        let islands = from.iter().copied().filter(|&c| targets::filters::land_type::<{ lands::sub(Subtype::Island) }>(q, &p.asker, c)).collect();
        let slots = vec![Slot { from: islands, called: "Island card" }, Slot { from: from.clone(), called: "other card" }];
        Take { from, rule: Selection::new(Count::Exactly(2)), slots }
    },
    pay: |g, _, chosen| {
        g.discard_paying(chosen, &chosen[..1]);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, _| "Discard an Island card and another card".into(),
    ..DISCARD
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target),
    ways: &[way(
        Cost { parts: PayParts::of(PayPart::new(&AN_ISLAND_CARD_AND_ANOTHER, 2)), ..Cost::NONE },
        ZoneKind::Hand,
        "Discard an Island card and another card",
    )],
    ..oracle::FOIL
};
