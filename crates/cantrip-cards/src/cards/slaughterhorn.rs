use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{G}"),
        effects::target_creature_gets::<3, 2>,
        "Bloodrush \u{2014} {G}, Discard this card: Target attacking creature gets +3/+2 until end of turn.",
    )],
    ..oracle::SLAUGHTERHORN
};
