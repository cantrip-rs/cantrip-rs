use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Other creatures you control have exalted" (CR 113.6, 613.1f): each one gets an exalted ability of its own (CR 113.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::EXALTED],
    delayed: &[triggers::EXALTED],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::grant_delayed_ability,
        "Other creatures you control have exalted. (If a creature has multiple instances of exalted, each triggers separately.)",
    )],
    ..oracle::SUBLIME_ARCHANGEL
};
