use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Mill a card, then draw cards equal to the milled card's mana value." (CR 701.17a, 202.3, 121.1): the mana value of the card
/// milled, read where it went, the graveyard or the exile a replacement sent it to (CR 701.17c). An empty library mills nothing, so
/// nothing is drawn.
fn mill_then_draw_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 1);
    if let Some(&card) = milled.first() {
        let n = g.mana_value(card);
        g.draw(item.controller, n);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_then_draw_its_mana_value),
    ..oracle::HEED_THE_MISTS
};
