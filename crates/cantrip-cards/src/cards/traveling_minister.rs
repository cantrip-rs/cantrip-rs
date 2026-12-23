use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_creature_gets_and_you_gain_life::<1, 0, 1>,
            "{T}: Target creature gets +1/+0 until end of turn. You gain 1 life. Activate only as a sorcery.")
            .targets(&[targets::CREATURE])
            .sorcery_speed(),
    ],
    ..oracle::TRAVELING_MINISTER
};
