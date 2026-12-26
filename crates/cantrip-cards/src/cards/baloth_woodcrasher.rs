use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Landfall \u{2014} Whenever a land you control enters, this creature gets +4/+4 and gains trample until end of turn." (CR 611.2a,
/// 613.4c, 702.19): one instruction of two continuous effects from the ability's source, which do nothing once it has left the
/// battlefield (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::this_gets_and_gains_trample::<4, 4>,
        "Landfall \u{2014} Whenever a land you control enters, this creature gets +4/+4 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)",
    )],
    ..oracle::BALOTH_WOODCRASHER
};
