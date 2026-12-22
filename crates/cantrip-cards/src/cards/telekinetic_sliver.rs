use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, effects::tap_targets, "{T}: Tap target permanent.").targets(&[targets::PERMANENT])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{T}: Tap target permanent.\"",
    )],
    ..oracle::TELEKINETIC_SLIVER
};
