use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. You gain 5 life." (CR 701.6, 119.3, 608.2c): the countering comes first and the life second. A spell
/// that can't be countered is a legal target and the life is still gained; with the target gone nothing is (CR 608.2b).
fn counter_and_gain_5_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::gain_life(g, item, 5)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_gain_5_life),
    ..oracle::FALL_OF_THE_GAVEL
};
