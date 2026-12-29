use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

/// "Draw three cards", and the discard to come "at the beginning of the next end step" (CR 603.7).
fn draw_three_then_discard_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    delayed::at_next_end_step(g, item, 0, Target::None);
    Ok(())
}

/// The discard, chosen by the controller as the delayed ability resolves (CR 701.9a): three cards from their hand, or every
/// card in it if it holds fewer, and nothing asked when it is empty.
fn discard_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::discard_chosen(g, item.controller, item.object, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_three_then_discard_later),
    delayed: &[delayed_trigger(discard_three, "Discard three cards at the beginning of the next end step.")],
    ..oracle::IDEAS_UNBOUND
};
