use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "All Sliver creatures have "{T}: This creature deals 2 damage to any target and 3 damage to itself."" (CR 613.1f, 113.6).
/// The granted ability is the one Psionic Entity prints: its source is the Sliver that has it, and it is subject to summoning
/// sickness like any {T} ability; every Sliver creature, under either controller, gets it.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::damage_target_and_source::<2, 3>, "{T}: This creature deals 2 damage to any target and 3 damage to itself.")
        .targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Sliver creatures have \"{T}: This creature deals 2 damage to any target and 3 damage to itself.\"",
    )],
    ..oracle::PSIONIC_SLIVER
};
