use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top three cards of your library. Target opponent chooses one of those cards. Put that card into your graveyard, then
/// draw two cards." (CR 701.20a, 608.2c, 121.1): the opponent chooses, and the two cards drawn are the library's top two once the
/// chosen one has gone. With fewer than three cards, those there are revealed and two cards are drawn all the same (the 2007-05-01
/// ruling).
fn opponent_bins_one_of_three_then_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let revealed = top_of_library(g, you, 3);
    g.reveal(you, &revealed);
    g.end_sentence();
    let chosen = choose::select(g, opponent, item.object, Purpose::PutIntoGraveyard, revealed, select::cards(select::exactly(1)))?;
    g.put_into_graveyard(&chosen);
    g.end_sentence();
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}, {T}"),
        opponent_bins_one_of_three_then_draw_two,
        "{5}, {T}: Reveal the top three cards of your library. Target opponent chooses one of those cards. Put that card into your graveyard, then draw two cards.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::THRAN_TOME
};
