use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 3, then reveal the top card of your library. Draw cards equal to that card's mana value." The scry is done in full
/// (CR 608.2c), then the card on top is revealed and its mana value read as it is then (CR 202.3): a land or an X card in the
/// library is 0, so nothing is drawn.
fn scry_three_then_draw_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(top) = effects::scry_then_reveal_top::<3>(g, item)? {
        let value = g.mana_value(top);
        effects::draw(g, item, value)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], scry_three_then_draw_its_mana_value), ..oracle::INTERPRET_THE_SIGNS };
