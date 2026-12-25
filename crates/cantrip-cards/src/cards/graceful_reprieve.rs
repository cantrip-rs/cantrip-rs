use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under its owner's control" (CR 603.7c, 110.2a): the card the creature became in the
/// graveyard, if it is still there (CR 400.7e). A token has ceased to exist (CR 111.7).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    effects::return_what_it_became(g, creature, false, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::this_turn_watching_target_0),
    delayed: &[triggered(triggers::THIS_DIES, return_that_card, "When target creature dies this turn, return that card to the battlefield under its owner's control.")],
    ..oracle::GRACEFUL_REPRIEVE
};
