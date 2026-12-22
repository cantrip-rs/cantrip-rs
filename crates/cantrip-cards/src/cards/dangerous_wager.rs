use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard your hand, then draw two cards." The draw happens whatever the hand was (an empty one just draws two).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DANGEROUS_WAGER };
