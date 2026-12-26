use cantrip_api::*;
use cantrip_mechanics::{evolve, statics};
use cantrip_oracle as oracle;

/// "Other creatures you control have evolve" (CR 113.6, 613.1f): each one gets an evolve ability of its own (CR 113.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[evolve::EVOLVE],
    delayed: &[evolve::EVOLVE],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::grant_delayed_ability,
        "Other creatures you control have evolve.",
    )],
    ..oracle::TYRANID_PRIME
};
