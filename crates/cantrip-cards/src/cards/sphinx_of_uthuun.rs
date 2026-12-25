use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top five cards of your library. An opponent separates those cards into two piles. Put one
/// pile into your hand and the other into your graveyard." (CR 701.20a, 700.3, 608.2c-d): the steps are
/// `choose::reveal_top_cards_two_piles_one_to_hand_other_to_graveyard::<5, false>`: the cards are revealed to every player, an opponent
/// separates them without being targeted (CR 115.10a), and the controller chooses the pile to keep, either pile possibly empty.
fn reveal_five_opponent_separates_you_choose_a_pile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::reveal_top_cards_two_piles_one_to_hand_other_to_graveyard::<5, false>(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_five_opponent_separates_you_choose_a_pile,
        "When this creature enters, reveal the top five cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard.",
    )],
    ..oracle::SPHINX_OF_UTHUUN
};
