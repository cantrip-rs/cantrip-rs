use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library" (CR 701.24a). Primal Command itself is still on the stack, so it is not
/// among the cards. Nothing for a player who is no longer a legal target (CR 608.2b).
fn target_player_shuffles_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::shuffle_graveyard_into_library(g, player);
    }
    Ok(())
}

/// "Search your library for a creature card, reveal it, put it into your hand, then shuffle" (CR 701.23): the search may find nothing
/// (CR 701.23b).
fn search_for_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::CREATURE_CARD, true)?;
    Ok(())
}

/// Choose two; the modes chosen are performed in the order printed (CR 700.2, 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::target_player_gains::<7>, "Target player gains 7 life.").targets(&[targets::PLAYER]),
    mode(effects::put_first_target_on_top_of_library, "Put target noncreature permanent on top of its owner's library.")
        .targets(&[targets::NONCREATURE_PERMANENT]),
    mode(target_player_shuffles_graveyard, "Target player shuffles their graveyard into their library.").targets(&[targets::PLAYER]),
    mode(search_for_a_creature_card, "Search your library for a creature card, reveal it, put it into your hand, then shuffle."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PRIMAL_COMMAND };
