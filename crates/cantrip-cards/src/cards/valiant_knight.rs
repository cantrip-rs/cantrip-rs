use cantrip_api::*;
use cantrip_mechanics::effects::of_subtype_you_control_gain_until_end_of_turn;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other Knights you control get +1/+1." (CR 613.1f, 613.4c): a layer 7c effect over the other Knight creatures you control.
/// "{3}{W}{W}: Knights you control gain double strike until end of turn." (CR 611.2a, 702.4): the grant is locked in on resolution,
/// so a Knight that enters later does not get it, and the grant includes this creature (it is a Knight).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
        plus_pt::<1, 1>,
        "Other Knights you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{3}{W}{W}"),
        of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Knight) }, { Keywords::of(&[Keyword::DoubleStrike]).0 }>,
        "{3}{W}{W}: Knights you control gain double strike until end of turn.",
    )],
    ..oracle::VALIANT_KNIGHT
};
