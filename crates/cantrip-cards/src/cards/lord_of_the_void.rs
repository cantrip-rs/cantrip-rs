use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{choose, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top seven cards of that player's library, then put a creature card from among them onto the battlefield under
/// your control." (CR 701.13a, 608.2c, 400.7j): the seven leave together, then you must choose one creature card among the
/// cards this exiled, wherever they are now (the ruling: not optional); with none, nothing is put onto the battlefield.
fn exile_seven_and_take_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let top = top_of_library(g, player, 7);
    let exiled = g.exile_all(&top);
    g.end_sentence();
    let rule = Selection::new(exactly(1)).with(select::CREATURE).called("creature");
    if let Some(&creature) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, exiled, rule)?.first() {
        g.put_onto_battlefield(creature, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_seven_and_take_a_creature,
        "Whenever this creature deals combat damage to a player, exile the top seven cards of that player's library, then put a creature card from among them onto the battlefield under your control.",
    )],
    ..oracle::LORD_OF_THE_VOID
};
