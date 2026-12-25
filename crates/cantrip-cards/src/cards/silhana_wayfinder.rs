use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::library;
use cantrip_mechanics::select;
use cantrip_mechanics::top_of_library;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal a creature or land card from among them and put it on top of your
/// library. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20). The one chosen is put on top
/// after the rest go to the bottom, so the rest never sit above it.
fn look_for_a_creature_or_land_to_put_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let looked = top_of_library(g, player, 4);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(player, &looked);
    let chosen = choose::select(g, player, item.object, Purpose::PutOnTop, looked.clone(), select::CREATURE_OR_LAND_CARD)?;
    let rest: Vec<ObjectId> = looked.iter().copied().filter(|c| !chosen.contains(c)).collect();
    library::rest_to_bottom_in_random_order(g, player, &rest);
    if let Some(&top) = chosen.first() {
        g.reveal(player, &chosen);
        g.arrange_library(player, &[top], &[]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_creature_or_land_to_put_on_top,
        "When this creature enters, look at the top four cards of your library. You may reveal a creature or land card from among them and put it on top of your library. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SILHANA_WAYFINDER
};
