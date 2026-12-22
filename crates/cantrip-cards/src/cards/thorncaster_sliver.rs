use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "Whenever this creature attacks, it deals 1 damage to any target."" (CR 603.2, 120.3). The
/// damage comes from the creature that has the ability, so it is that Sliver that a Thorncaster Sliver grants it to.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(THIS_ATTACKS, effects::damage_first_target::<1>, "Whenever this creature attacks, it deals 1 damage to any target.")
        .targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"Whenever this creature attacks, it deals 1 damage to any target.\"",
    )],
    ..oracle::THORNCASTER_SLIVER
};
