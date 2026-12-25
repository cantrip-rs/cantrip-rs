use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{R}"),
        effects::target_creature_gets::<3, 3>,
        "Bloodrush \u{2014} {R}, Discard this card: Target attacking creature gets +3/+3 until end of turn.",
    )],
    ..oracle::RUBBLEBELT_MAAKA
};
