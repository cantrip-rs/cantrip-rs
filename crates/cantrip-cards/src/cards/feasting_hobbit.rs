use cantrip_api::*;
use cantrip_mechanics::{combat, devour};
use cantrip_oracle as oracle;

/// "Devour Food 3" (CR 702.82c) and "Creatures with power less than this creature's power can't block it." (CR 509.1b).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::food::<3>),
    block_rules: &[combat::power_less_than_its_cant_block_it],
    ..oracle::FEASTING_HOBBIT
};
