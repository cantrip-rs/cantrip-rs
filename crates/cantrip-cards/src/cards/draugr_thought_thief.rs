use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top card of target player's library. You may put that card into their graveyard."
/// (CR 701.20e, 115.1, 608.2c): the controller of the creature looks at the top card of the targeted player's library, then
/// decides whether to put that card into that player's graveyard (CR 400.3, 400.7). An empty library shows nothing and asks nothing.
fn look_at_then_may_mill_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(&top) = g.state().zone(Zone::library(player)).first() else { return Ok(()) };
    g.look_at(item.controller, &[top]);
    if effects::ask_may(g, item.controller, item.object, Purpose::PutIntoGraveyard)? {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_then_may_mill_it,
        "When this creature enters, look at the top card of target player's library. You may put that card into their graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DRAUGR_THOUGHT_THIEF
};
