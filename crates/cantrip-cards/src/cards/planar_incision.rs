use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target artifact or creature, then return it to the battlefield under its owner's control with a +1/+1 counter on it."
/// (CR 400.7, 122.6): a new object under its owner's control, entering with the counter. A token ceases to exist in exile and
/// does not return (CR 111.7).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE], effects::exile_target_then_return_with_a_plus_one_counter),
    ..oracle::PLANAR_INCISION
};
