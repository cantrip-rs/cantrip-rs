use cantrip_api::*;
use cantrip_mechanics::{effects, same_name};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it has the same name as a card in your graveyard, put it into your graveyard.
/// Otherwise, draw a card." (CR 701.20a, 400.3, 121.1): the top card is revealed; one named as a card in the graveyard
/// goes there, and any other is drawn. An empty library has no top card to reveal, so the draw is all that is left (CR 704.5b).
fn reveal_then_graveyard_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let who = item.controller;
    let top = g.state().library_cards(who).next();
    if let Some(top) = top {
        g.reveal(who, &[top]);
        g.end_sentence();
        let graveyard = g.state().graveyard_cards(who).collect::<Vec<_>>();
        if graveyard.into_iter().any(|card| same_name(g, top, card)) {
            g.put_into_graveyard(&[top]);
            return Ok(());
        }
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        reveal_then_graveyard_or_draw,
        "{4}, {T}: Reveal the top card of your library. If it has the same name as a card in your graveyard, put it into your graveyard. Otherwise, draw a card.",
    )],
    ..oracle::CANDLES_OF_LENG
};
