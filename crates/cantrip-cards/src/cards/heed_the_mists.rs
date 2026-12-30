use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Mill a card, then draw cards equal to the milled card's mana value." (CR 701.17a, 202.3, 121.1): the mana value of the card
/// milled, read where it went, the graveyard or where a replacement effect sent it. If a replacement effect has more than
/// one card milled (Bruvac the Grandiloquent), their mana values are added up (CR 701.17d); with none milled nothing is drawn.
fn mill_then_draw_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 1).milled;
    let total: u32 = milled.into_iter().map(|card| g.mana_value(card)).sum();
    g.end_sentence();
    g.draw(item.controller, total);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_then_draw_its_mana_value),
    ..oracle::HEED_THE_MISTS
};
