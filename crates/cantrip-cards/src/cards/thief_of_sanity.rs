use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, look at the top three cards of that player's library, exile one of
/// them face down, then put the rest into their graveyard. You may cast that card for as long as it remains exiled, and mana of
/// any type can be spent to cast that spell" (CR 510.2, 406.3, 400.7, 609.4b). The controller looks at the three and
/// chooses the one exiled, the only one if there is only one; the rest go to the graveyard together. The permission is to cast (a land
/// is not cast), for the card's own costs and timing, while it stays exiled.
fn look_at_top_three_exile_one_face_down_rest_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(whose) = item.subject else { return Ok(()) };
    let you = item.controller;
    let looked = top_of_library(g, whose, 3);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::CARD)?;
    library::exile_face_down_may_look_and_play(g, &chosen, you, PlayGrant { any_type: true, ..PlayGrant::CAST });
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !chosen.contains(card)).collect();
    if !rest.is_empty() {
        g.put_into_graveyard(&rest);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        look_at_top_three_exile_one_face_down_rest_to_graveyard,
        "Whenever this creature deals combat damage to a player, look at the top three cards of that player's library, exile one of them face down, then put the rest into their graveyard. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.",
    )],
    ..oracle::THIEF_OF_SANITY
};
