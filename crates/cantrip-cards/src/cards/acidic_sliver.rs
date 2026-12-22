use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "All Slivers have "{2}, Sacrifice this permanent: This permanent deals 2 damage to any target."" (CR 613.1f, 602.1). The
/// sacrifice is of the permanent that has the ability, and it is the source of the damage.
pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{2}, Sacrifice this permanent: This permanent deals 2 damage to any target.")
        .targets(&[targets::ANY])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{2}, Sacrifice this permanent: This permanent deals 2 damage to any target.\"",
    )],
    ..oracle::ACIDIC_SLIVER
};
