use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(cost("{3}").and(SACRIFICE_THIS), effects::destroy_first_target, "{3}, Sacrifice this permanent: Destroy target permanent.").targets(&[targets::PERMANENT])],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{3}, Sacrifice this permanent: Destroy target permanent.\"",
    )],
    ..oracle::NECROTIC_SLIVER
};
