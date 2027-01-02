use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return X target nonland permanents to their owners' hands." (CR 601.2b-c, 107.3a, 608.2b): the slot is counted by the X
/// announced, and the targets still legal go together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT.counted()], effects::return_each_target_to_hand),
    ..oracle::DISTORTING_WAKE
};
