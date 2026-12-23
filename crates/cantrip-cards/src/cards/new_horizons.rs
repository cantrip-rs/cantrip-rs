use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::this_enters),
        effects::plus_one_counter_on_target,
        "When this Aura enters, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    statics: &[mana::ENCHANTED_LAND_HAS_TAP_ADD_TWO_ANY_ONE_COLOR],
    delayed: &[mana::TAP_ADD_TWO_ANY_ONE_COLOR],
    enchant: Some(targets::LAND),
    ..oracle::NEW_HORIZONS
};
