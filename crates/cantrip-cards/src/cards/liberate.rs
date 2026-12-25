use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Exile target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end
/// step." (CR 603.7, 400.7): the exile and the delayed return are the shared `exile_target_then_return_at_next_end_step_0`
/// (Kykar, Chief Kyle print it). The delayed ability returns the card it is about under its owner's control; a token exiled
/// this way has ceased to exist and does not return (CR 111.7). Nothing happens if the creature is no longer a legal target
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], delayed::exile_target_then_return_at_next_end_step_0),
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return that card to the battlefield under its owner's control at the beginning of the next end step.")],
    ..oracle::LIBERATE
};
