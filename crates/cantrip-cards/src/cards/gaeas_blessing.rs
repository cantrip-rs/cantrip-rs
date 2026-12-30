use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers::PUT_INTO_YOUR_GRAVEYARD_FROM_YOUR_LIBRARY};
use cantrip_oracle as oracle;

/// "Target player shuffles up to three target cards from their graveyard into their library. Draw a card." The shuffle is
/// the first instruction, the draw the second (CR 608.2c); the player is still shuffled when no card is left to go in.
fn shuffle_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::target_player_shuffles_chosen_graveyard_cards(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

/// "When this card is put into your graveyard from your library, shuffle your graveyard into your library." (CR 701.24c): the
/// graveyard as it stands then, this card in it.
fn shuffle_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::shuffle_graveyard_into_library(g, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, target(targets::card_in_their_graveyard).between(0, 3)], shuffle_then_draw),
    abilities: &[triggered(
        PUT_INTO_YOUR_GRAVEYARD_FROM_YOUR_LIBRARY,
        shuffle_graveyard,
        "When this card is put into your graveyard from your library, shuffle your graveyard into your library.",
    )],
    ..oracle::GAEAS_BLESSING
};
