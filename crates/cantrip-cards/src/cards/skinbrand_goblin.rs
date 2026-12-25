use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{R}"),
        effects::target_creature_gets::<2, 1>,
        "Bloodrush \u{2014} {R}, Discard this card: Target attacking creature gets +2/+1 until end of turn.",
    )],
    ..oracle::SKINBRAND_GOBLIN
};
