use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Auras you control have exalted." (CR 613.1f, 702.83): each Aura you control has an exalted ability of its own, and each
/// instance triggers when a creature you control attacks alone. Double strike is a core keyword.
pub static CARD: CardDef = CardDef {
    delayed: &[triggers::EXALTED],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Aura) }>,
        statics::grant_delayed_ability,
        "Auras you control have exalted.",
    )],
    ..oracle::RASHEL_FIST_OF_TORM
};
