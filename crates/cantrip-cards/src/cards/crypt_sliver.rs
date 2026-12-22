use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, regenerate::target_effect, "{T}: Regenerate target Sliver.").targets(&[targets::SLIVER])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{T}: Regenerate target Sliver.\"",
    )],
    ..oracle::CRYPT_SLIVER
};
