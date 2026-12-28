use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When target creature other than this creature dies this turn" (CR 603.7a-c): a delayed ability about that creature for the rest of
/// the turn, whoever controls it as it dies.
fn watch_for_its_death(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    delayed::this_turn(g, item, creature);
    Ok(())
}

/// "Return that card to the battlefield under your control" (CR 603.7c, 400.7e): under the control of the player who activated the
/// ability (CR 603.7d-e). A token has ceased to exist (the 2006-07-15 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        watch_for_its_death,
        "{T}: When target creature other than this creature dies this turn, return that card to the battlefield under your control.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    delayed: &[triggered(
        triggers::THIS_DIES,
        effects::return_the_subject_under_your_control,
        "When target creature other than this creature dies this turn, return that card to the battlefield under your control.",
    )],
    ..oracle::ADARKAR_VALKYRIE
};
