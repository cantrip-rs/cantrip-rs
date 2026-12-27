use cantrip_api::*;
use cantrip_mechanics::{statics, triggers::SQUAD};
use cantrip_oracle as oracle;

/// "Squad {2}" (CR 702.157a) makes a token copy for each payment, and "Other creatures you control get +1/+1." (CR 613.4c).
pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{2}")),
    abilities: &[SQUAD],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1.",
    )],
    ..oracle::ULTRAMARINES_HONOUR_GUARD
};
