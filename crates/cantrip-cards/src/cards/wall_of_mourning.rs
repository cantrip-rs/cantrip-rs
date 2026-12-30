use cantrip_api::*;
use cantrip_mechanics::{coven, library, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile a card from the top of your library face down for each opponent you have." (CR 406.3): nobody may look at them (the ruling).
fn exile_a_card_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count();
    let cards = top_of_library(g, item.controller, opponents);
    let by = g.linked(item);
    g.exile_face_down(&cards, Some(by));
    Ok(())
}

/// "Put a card exiled with this creature into its owner's hand." (CR 607.2a): since nobody may look at them, one at random (the ruling).
fn return_an_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    if let Some(card) = library::random_of(g, &exiled) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_a_card_for_each_opponent,
            "When this creature enters, exile a card from the top of your library face down for each opponent you have.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            return_an_exiled_card,
            "Coven — At the beginning of your end step, if you control three or more creatures with different powers, put a card exiled with this creature into its owner's hand.",
        )
        .condition(coven::you_control_asked),
    ],
    ..oracle::WALL_OF_MOURNING
};
