use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Robot" is any permanent that is a Robot, a creature or not (CR 109.2).
const ROBOT: TargetSpec = target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Robot) }>);

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{R}"), effects::target_creature_gets::<2, 0>, "{2}{R}: Target Robot gets +2/+0 until end of turn.").targets(&[ROBOT]),
    ],
    ..oracle::ONE_CLOWN_BAND
};
