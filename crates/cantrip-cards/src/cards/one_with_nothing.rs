use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Discard your hand." The whole hand goes at once with no choice; an empty hand discards nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ONE_WITH_NOTHING };
