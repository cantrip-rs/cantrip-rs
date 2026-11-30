use cantrip_api::*;
use cantrip_mechanics::statics::{have_indestructible, other_permanents_you_control};
use cantrip_oracle as oracle;

/// "Flying, vigilance, indestructible" are core keywords (CR 702.9, 702.20, 702.12), printed in the content JSON. "Other
/// permanents you control have indestructible." is a layer-6 static ability (CR 613.1f) over every other permanent of
/// any type its controller controls; Avacyn's own indestructible is the printed keyword, not this grant.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_permanents_you_control, have_indestructible, "Other permanents you control have indestructible.")],
    ..oracle::AVACYN_ANGEL_OF_HOPE
};
