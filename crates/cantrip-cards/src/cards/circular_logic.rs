use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1} for each card in your graveyard" (CR 118.12): the cards are counted as
/// the spell resolves, while this spell is still on the stack and not yet in the graveyard (CR 608.2n), so it is not counted.
/// The payment is asked even when it is {0} (CR 118.5). Nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().zone(Zone::graveyard(item.controller)).len() as u32;
    counter_unless_pays(g, item, 0, generic(cards))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effect),
    madness: Some(mana("{U}")),
    ..oracle::CIRCULAR_LOGIC
};
