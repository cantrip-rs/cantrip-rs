use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, plus_pt, your_creatures_during_your_turn};
use cantrip_oracle as oracle;

/// "During your turn, creatures you control get +1/+0 and have trample." The trample part is a layer 6 static (CR 613.1f, 702.19) and
/// the power part a layer 7c static (CR 613.4c), both on the creatures its controller controls (CR 109.5) only while it is that
/// player's turn (CR 604.1). Each applies at any moment (CR 611.3a), and both end when the Riot leaves the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            your_creatures_during_your_turn,
            have_trample,
            "During your turn, creatures you control get +1/+0 and have trample.",
        ),
        static_ability(
            Layer::PtModify,
            your_creatures_during_your_turn,
            plus_pt::<1, 0>,
            "During your turn, creatures you control get +1/+0 and have trample.",
        )
        .continues(),
    ],
    ..oracle::STREET_RIOT
};
