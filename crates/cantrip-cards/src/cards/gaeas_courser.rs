use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, triggers};
use cantrip_oracle as oracle;

/// "If there are three or more creature cards in your graveyard" (CR 603.4), judged as the creature attacks and again as the
/// trigger resolves. Creature cards only, never tokens or other permanent cards (CR 205.2a).
fn three_creature_cards_in_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    creature_cards_in_graveyard(q, asker.controller) >= 3
}

/// "Whenever this creature attacks, if there are three or more creature cards in your graveyard, draw a card." (CR 603.1; the
/// "if" is an intervening if, CR 603.4: no trigger goes on the stack with fewer, and it does nothing if they are gone as it
/// resolves.)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature attacks, if there are three or more creature cards in your graveyard, draw a card.",
    )
    .condition(three_creature_cards_in_your_graveyard)],
    ..oracle::GAEAS_COURSER
};
