use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target artifact or creature, then return that card to the battlefield under its owner's control with a +1/+1 counter on
/// it." (CR 400.7, 122.6): the shared `exile_target_then_return_with_a_plus_one_counter` exiles and returns at once, as a new object,
/// under the owner's control. A token exiled this way ceases to exist and does not return (CR 111.7). Nothing happens if the target
/// is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE], effects::exile_target_then_return_with_a_plus_one_counter),
    ..oracle::SPACESHIFT
};
