use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself_while_you_control_another};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "This creature has flying as long as you control another Merfolk" (CR 604.1, 613.1f, 702.9): only this creature, and only while
/// its controller controls another Merfolk; an opponent's Merfolk does not count. The flying is a layer-6 ability (CR 613.1f).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_another::<{ lands::sub(Subtype::Merfolk) }>,
        have_flying,
        "This creature has flying as long as you control another Merfolk.",
    )],
    ..oracle::SHAPER_APPRENTICE
};
