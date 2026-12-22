use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{2}"), regenerate::this_effect, "{2}: Regenerate this permanent.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{2}: Regenerate this permanent.\"",
    )],
    ..oracle::CLOT_SLIVER
};
