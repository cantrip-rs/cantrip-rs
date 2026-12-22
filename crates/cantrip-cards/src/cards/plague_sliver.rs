use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "All Slivers have "At the beginning of your upkeep, this permanent deals 1 damage to you."" (CR 603.2, 120.3). "Your upkeep" is
/// the upkeep of the player who controls each Sliver that has it, so each Sliver's controller takes the damage at their own upkeep.
/// `YOUR_UPKEEP` has no subject object, so the damage is the ability's source to its controller (`source_deals_one_to_controller`),
/// the controller of the Sliver that has the granted ability.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(YOUR_UPKEEP, effects::source_deals_one_to_controller, "At the beginning of your upkeep, this permanent deals 1 damage to you.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"At the beginning of your upkeep, this permanent deals 1 damage to you.\"",
    )],
    ..oracle::PLAGUE_SLIVER
};
