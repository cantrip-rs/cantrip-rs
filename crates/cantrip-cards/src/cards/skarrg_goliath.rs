use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{5}{G}{G}"),
        effects::target_creature_gets_and_gains_trample::<9, 9>,
        "Bloodrush \u{2014} {5}{G}{G}, Discard this card: Target attacking creature gets +9/+9 and gains trample until end of turn.",
    )],
    ..oracle::SKARRG_GOLIATH
};
