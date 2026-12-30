use cantrip_api::*;
use cantrip_mechanics::{effects, library::instant_or_sorcery_card, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, mill a card. If an instant or sorcery card was milled this way, transform this creature." (CR 701.17a,
/// 603.2, 608.2c): the card milled is checked as it lands in the graveyard, and the transformation happens only if one of those cards was an
/// instant or sorcery.
fn mill_a_card_then_transform_on_an_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 1);
    g.end_sentence();
    if milled.iter().any(|&card| instant_or_sorcery_card(g, card)) {
        effects::transform_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        mill_a_card_then_transform_on_an_instant_or_sorcery,
        "At the beginning of your upkeep, mill a card. If an instant or sorcery card was milled this way, transform this creature.",
    )],
    ..oracle::ABERRANT_RESEARCHER
};
