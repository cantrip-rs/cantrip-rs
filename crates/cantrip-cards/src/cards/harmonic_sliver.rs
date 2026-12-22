use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_first_target,
        "When this permanent enters, destroy target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"When this permanent enters, destroy target artifact or enchantment.\"",
    )],
    ..oracle::HARMONIC_SLIVER
};
