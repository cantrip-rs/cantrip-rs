use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{2}{R}"),
        effects::target_creature_gets_and_gains_first_strike::<3, 1>,
        "Bloodrush \u{2014} {2}{R}, Discard this card: Target attacking creature gets +3/+1 and gains first strike until end of turn.",
    )],
    ..oracle::VIASHINO_SHANKTAIL
};
