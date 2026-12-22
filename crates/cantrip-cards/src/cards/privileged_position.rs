use cantrip_api::*;
use cantrip_mechanics::statics::{have_hexproof, other_permanents_you_control};
use cantrip_oracle as oracle;

/// "Other permanents you control have hexproof." A static ability (CR 604.1) in layer 6 (CR 613.1f, 702.11), for as long as
/// Privileged Position is on the battlefield (CR 611.3b). The Position is not "other", so it can still be targeted; permanents
/// you control, of any type, get hexproof, so spells and abilities your opponents control cannot target them.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_permanents_you_control,
        have_hexproof,
        "Other permanents you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)",
    )],
    ..oracle::PRIVILEGED_POSITION
};
