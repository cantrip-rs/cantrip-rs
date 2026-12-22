use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "All Slivers have "{T}: This permanent deals 1 damage to target attacking or blocking creature."" (CR 613.1f, 602.1, 602.5a).
/// A granted {T} ability: summoning sickness applies to the Sliver that has it, as it does to any creature.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::damage_first_target::<1>, "{T}: This permanent deals 1 damage to target attacking or blocking creature.")
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{T}: This permanent deals 1 damage to target attacking or blocking creature.\"",
    )],
    ..oracle::QUILLED_SLIVER
};
