use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}{U}, {T}, Discard a card: Counter target noncreature spell." (CR 602.2, 701.9a): the card is discarded as the cost is paid,
/// so the creature must have a card in hand to pay with. Dwarven Armorer and Goblin Picker pay the same discard cost.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{U}").and(TAP).and(discard_cards(1)),
        effects::counter_first_target,
        "{U}{U}, {T}, Discard a card: Counter target noncreature spell.",
    )
    .targets(&[targets::NONCREATURE_SPELL])],
    ..oracle::STRONGHOLD_MACHINIST
};
