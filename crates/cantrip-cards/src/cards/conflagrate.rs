use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::COUNTED)], effects::damage_divided_among_targets),
    // X damage: the mana X from the hand, the cards discarded for its flashback cost.
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: None }),
    ways: &[flashback::way(cost("{R}{R}").and(discard_x_cards()), "Flashback\u{2014}{R}{R}, Discard X cards")],
    ..oracle::CONFLAGRATE
};
