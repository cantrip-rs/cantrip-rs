use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile
/// into your hand and the other into your graveyard." (CR 701.20a, 700.3, 608.2c-d): you separate the cards, either pile possibly
/// empty, and the opponent you choose as it resolves, who is not targeted (the rulings), chooses the pile you keep.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::reveal_top_cards_two_piles_one_to_hand_other_to_graveyard::<5, true>(g, item)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::STEAM_AUGURY };
