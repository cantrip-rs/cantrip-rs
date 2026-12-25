use cantrip_api::*;
use cantrip_mechanics::{delayed, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target artifact creature you control" (CR 115.1, 109.5): both types, as it is now, and not the source.
fn another_artifact_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_you_control_filter(q, asker, t) && (targets::ARTIFACT_CREATURE.filter)(q, asker, t)
}

/// "Return it to the battlefield tapped under your control" (CR 603.7e, 110.2a): under the player who activated the ability, whoever
/// owns the card. Every card a merged permanent became returns (CR 731.3c); a token has ceased to exist (CR 111.7), and a card that
/// has left the graveyard is a new object (CR 400.7).
fn return_tapped_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId, bool)> = g.found_all_after_move(creature).into_iter().map(|card| (card, item.controller, true)).collect();
    g.put_all_onto_battlefield_as(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP),
        delayed::this_turn_watching_target_0,
        "{1}{B}, {T}: Choose another target artifact creature you control. When that creature dies this turn, return it to the battlefield tapped under your control.",
    )
    .targets(&[target(another_artifact_creature_you_control)])],
    delayed: &[triggered(
        triggers::THIS_DIES,
        return_tapped_under_your_control,
        "When that creature dies this turn, return it to the battlefield tapped under your control.",
    )],
    ..oracle::CRYPTEK
};
