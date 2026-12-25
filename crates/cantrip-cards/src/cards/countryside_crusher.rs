use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, reveal the top card of your library. If it's a land card, put it into your graveyard and
/// repeat this process." (CR 701.20a, 608.2c.) One card at a time: each land is in the graveyard before the next card is
/// revealed, so "one or more land cards" triggers for each of them (CR 603.2c). The first nonland card stays on top; a library
/// with only lands is emptied.
fn reveal_lands_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    while let Some(&top) = top_of_library(g, you, 1).first() {
        g.reveal(you, &[top]);
        if !g.chars(top).is(CardType::Land) {
            break;
        }
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            reveal_lands_into_your_graveyard,
            "At the beginning of your upkeep, reveal the top card of your library. If it's a land card, put it into your graveyard and repeat this process.",
        ),
        // Each land card is its own event and its own trigger (CR 603.2c; The Gitrog Monster's "one or more" is the batched one).
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            effects::plus_one_counter_on_this,
            "Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::COUNTRYSIDE_CRUSHER
};
