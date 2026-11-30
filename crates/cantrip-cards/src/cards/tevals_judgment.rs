use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Choose one that hasn't been chosen this turn" (CR 700.2b): each mode is asked of the event history, by this object, this
/// turn; with all three chosen the ability is removed as it would be put on the stack (CR 603.3c).
static MODAL: ModalDef = modes(&[
    mode(|g, item| effects::draw(g, item, 1), "Draw a card."),
    mode(tokens::create_a_treasure, "Create a Treasure token."),
    mode(|g, item| tokens::create(g, item.controller, &tokens::ZOMBIE_DRUID, 1).map(|_| ()), "Create a 2/2 black Zombie Druid creature token."),
])
.allowed(history::mode_not_chosen_this_turn);

/// The Treasure and Zombie Druid tokens.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::ZOMBIE_DRUID];

/// "Whenever one or more cards leave your graveyard, ...": one trigger for the cards that leave together (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
        &MODAL,
        "Whenever one or more cards leave your graveyard, choose one that hasn't been chosen this turn \u{2014} draw a card; or create a Treasure token; or create a 2/2 black Zombie Druid creature token.",
    )
    .once_per_batch()],
    ..oracle::TEVALS_JUDGMENT
};
