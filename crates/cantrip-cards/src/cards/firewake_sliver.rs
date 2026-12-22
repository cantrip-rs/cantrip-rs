use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "All Sliver creatures have haste." (CR 613.1f, layer 6) and "All Slivers have "{1}, Sacrifice this permanent: Target Sliver
/// creature gets +2/+2 until end of turn."" (CR 113.6): the granted ability is each Sliver's own, so the sacrifice is of the
/// Sliver that has it. The target is a Sliver creature under either player's control (CR 612.2, read through the granted text).
pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effects::target_creature_gets::<2, 2>,
        "{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of turn.",
    )
    .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Sliver) }>)])],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::have_haste,
            "All Sliver creatures have haste.",
        ),
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::has_delayed_ability::<0>,
            "All Slivers have \"{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of turn.\"",
        ),
    ],
    ..oracle::FIREWAKE_SLIVER
};
