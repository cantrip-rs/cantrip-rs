use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your
/// graveyard." (CR 701.20a, 404.3, 608.2c): one instruction, nothing chosen: every land card goes to the hand and every other
/// card to the graveyard, together. A library with fewer cards reveals what it has (CR 609.3).
fn mulch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 4);
    g.reveal(you, &revealed);
    let (lands, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&card| g.chars(card).is(CardType::Land));
    instruction(g, |g| {
        g.return_to_hand_revealed(&lands);
        g.put_into_graveyard(&rest);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], mulch), ..oracle::MULCH };
