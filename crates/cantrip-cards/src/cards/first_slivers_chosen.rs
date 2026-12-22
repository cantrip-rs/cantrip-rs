use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have exalted." (CR 613.1f, 702.83): each of them has its own instance, and each instance triggers,
/// whichever creature of its controller attacks alone.
pub static CARD: CardDef = CardDef {
    delayed: &[triggers::EXALTED],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have exalted.",
    )],
    ..oracle::FIRST_SLIVERS_CHOSEN
};
