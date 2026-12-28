use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. You gain 5 life." (CR 701.6, 119.3, 608.2c): the countering comes first and the life second. A spell
/// that can't be countered is a legal target and the life is still gained; with the target gone nothing is (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_and_gain_life::<5>),
    ..oracle::FALL_OF_THE_GAVEL
};
