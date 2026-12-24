use cantrip_api::*;
use cantrip_mechanics::{cipher, delayed, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. Return it to the battlefield under its owner's control at the beginning of the next end step. Cipher"
/// (CR 603.7, 702.99a): the exile and its delayed return (the card's delayed ability 1), then the encoding. Cipher's trigger is
/// delayed ability 0, the one the encoded creature has (cipher's contract: `TRIGGER` first).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::exile_target_then_return_at_next_end_step(g, item, 0, 1);
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    statics: &[cipher::STATIC],
    delayed: &[
        cipher::TRIGGER,
        delayed_trigger(
            delayed::return_subject_to_battlefield,
            "Return it to the battlefield under its owner's control at the beginning of the next end step.",
        ),
    ],
    ..oracle::VOIDWALK
};
