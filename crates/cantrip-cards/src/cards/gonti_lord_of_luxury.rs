use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When Gonti enters, look at the top four cards of target opponent's library, exile one of them face down, then put the rest on
/// the bottom of that library in a random order. You may cast that card for as long as it remains exiled, and mana of any type can
/// be spent to cast that spell" (CR 401.4, 406.3, 609.4b). The controller looks at the four and chooses the one exiled, the only one if there is only one; the
/// rest go to the bottom of the opponent's library in a random order. The permission is to cast (a land is not cast), for the
/// card's own costs and timing, while it stays exiled. With the target no longer legal nothing happens (CR 608.2b).
fn look_at_top_four_exile_one_face_down_rest_to_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let looked = top_of_library(g, opponent, 4);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::CARD)?;
    library::exile_face_down_may_look_and_play(g, &chosen, you, PlayGrant { any_type: true, ..PlayGrant::CAST });
    library::rest_to_bottom_in_random_order(g, opponent, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        look_at_top_four_exile_one_face_down_rest_to_bottom,
        "When Gonti enters, look at the top four cards of target opponent's library, exile one of them face down, then put the rest on the bottom of that library in a random order. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::GONTI_LORD_OF_LUXURY
};
