use cantrip_api::*;
use cantrip_mechanics::library::reveal_until;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, reveal the top card of your library. If it's a land card, put it into your graveyard and
/// repeat this process." (CR 701.20a.) The cards are revealed down to the first nonland card, which stays on top; the lands
/// revealed above it all go to the graveyard, each one a card put there (CR 400.3). A library with only lands is emptied.
fn reveal_lands_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (_nonland, lands) = reveal_until(g, item.controller, &|q, card| !q.chars(card).is(CardType::Land));
    g.put_into_graveyard(&lands);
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
