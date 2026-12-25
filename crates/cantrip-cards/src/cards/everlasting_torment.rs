use cantrip_api::*;
use cantrip_mechanics::statics::{damage_cant_be_prevented, players_cant_gain_life};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[players_cant_gain_life],
    unpreventable_damage: &[damage_cant_be_prevented],
    // "All damage is dealt as though its source had wither" (CR 702.80a): whatever the source and whoever controls it.
    wither_damage: &[|_, _| true],
    ..oracle::EVERLASTING_TORMENT
};
