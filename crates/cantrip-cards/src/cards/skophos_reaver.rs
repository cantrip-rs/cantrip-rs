use cantrip_api::*;
use cantrip_mechanics::statics::{itself_during_your_turn, plus_pt};
use cantrip_oracle as oracle;

/// "During your turn, this creature gets +2/+0." (CR 604.1, 613.4c, 611.3a): a layer 7c power change, judged only while its
/// controller is the active player (CR 500.1). Madness {1}{R} (CR 702.35a) is the engine's; the discard into exile and the
/// cast for the madness cost are not written here.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_during_your_turn,
        plus_pt::<2, 0>,
        "During your turn, this creature gets +2/+0.",
    )],
    madness: Some(mana("{1}{R}")),
    ..oracle::SKOPHOS_REAVER
};
