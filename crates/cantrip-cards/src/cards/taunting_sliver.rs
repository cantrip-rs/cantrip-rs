use cantrip_api::*;
use cantrip_mechanics::{goad, lands, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "When this creature enters, goad target creature an opponent controls."" (CR 613.1f, 701.15): the
/// ability is the entering Sliver's own, Taunting Sliver's too.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_ENTERS, goad::goad_first_target, "When this creature enters, goad target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"When this creature enters, goad target creature an opponent controls.\"",
    )],
    ..oracle::TAUNTING_SLIVER
};
