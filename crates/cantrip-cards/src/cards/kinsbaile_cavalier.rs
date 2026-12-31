use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_double_strike, your_creatures_of_subtype};
use cantrip_oracle as oracle;

/// "Knight creatures you control have double strike." (CR 613.1f, 702.4): a layer 6 grant to each Knight creature you control, this
/// creature among them, so it has double strike too.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_of_subtype::<{ lands::sub(Subtype::Knight) }>,
        have_double_strike,
        "Knight creatures you control have double strike.",
    )],
    ..oracle::KINSBAILE_CAVALIER
};
