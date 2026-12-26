use cantrip_api::*;
use cantrip_mechanics::{crew::crew, face_down, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Put the top two cards of that player's library onto the battlefield face down under your control. They're 2/2 Cyberman artifact
/// creatures" (CR 708.2a, 708.3, 110.2a): the damaged player is the trigger's subject, the cards enter together, and only their controller
/// may look at them (CR 708.5). As many as the library has.
fn take_the_top_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId)> = top_of_library(g, player, 2).into_iter().map(|card| (card, item.controller)).collect();
    let cyberman = g.card_id(&face_down::CYBERMAN);
    g.put_all_onto_battlefield_face_down_as(&cards, cyberman)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            take_the_top_two,
            "Whenever this Vehicle deals combat damage to a player, put the top two cards of that player's library onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.",
        ),
        crew(4, "Crew 4"),
    ],
    ..oracle::CYBERSHIP
};

pub static EXTRA: &[&CardDef] = &[&face_down::CYBERMAN];
