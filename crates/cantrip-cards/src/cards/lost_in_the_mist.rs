use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Return target permanent to its owner's hand." (CR 701.6a, 400.3): both targets are chosen as this is cast (the
/// ruling), any permanent serves, your own too, and each is judged on its own as this resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    if let Some(permanent) = targets::object(g, item, 1) {
        g.return_to_hand(&[permanent]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL, targets::PERMANENT], effect),
    ..oracle::LOST_IN_THE_MIST
};
