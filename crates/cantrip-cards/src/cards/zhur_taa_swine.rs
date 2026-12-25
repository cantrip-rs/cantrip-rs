use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{1}{R}{G}"),
        effects::target_creature_gets::<5, 4>,
        "Bloodrush \u{2014} {1}{R}{G}, Discard this card: Target attacking creature gets +5/+4 until end of turn.",
    )],
    ..oracle::ZHUR_TAA_SWINE
};
