use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target legendary creature gets +2/+2 until end of turn." (CR 602.2, 611.2a, 115.1): the tap is the cost, and any legendary
/// creature may be the target, whoever controls it; nothing happens if it is no longer legal as the ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<2, 2>, "{T}: Target legendary creature gets +2/+2 until end of turn.")
        .targets(&[targets::LEGENDARY_CREATURE])],
    ..oracle::SWORD_OF_THE_CHOSEN
};
