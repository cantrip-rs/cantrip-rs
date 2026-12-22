use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "That opponent chooses target creature": any creature, chosen by the opponent who controls the first one (CR 602.3). Who
/// chooses is judged only until they are decided on (`StackItem::opponent_choosing`): the creature stays a legal target though the
/// first one has changed controllers or left since.
fn creature_that_opponent_chooses(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    let decided = || q.state().stack.iter().rev().find(|i| i.object == asker.source && i.kind == StackKind::Activated).is_some_and(|i| i.opponent_choosing.is_some());
    let theirs = |first: ObjectId| q.slot_opponent() == Some(q.controller(first));
    (targets::CREATURE.filter)(q, asker, target) && (q.chosen_targets().first().and_then(|t| t.object()).is_none_or(theirs) || decided())
}

fn flip_for_which_dies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let slot = if g.flip_coin(item.controller) { 0 } else { 1 };
    g.end_sentence();
    let Some(creature) = targets::object(g, item, slot) else { return Ok(()) };
    g.destroy(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, flip_for_which_dies,
        "{T}: You choose target creature an opponent controls, and that opponent chooses target creature. Flip a coin. If you win the flip, destroy the creature you chose. If you lose the flip, destroy the creature your opponent chose.")
        .targets(&[
            targets::CREATURE_AN_OPPONENT_CONTROLS.labelled("Creature destroyed if the flip is won"),
            target(creature_that_opponent_chooses).labelled("Creature destroyed if the flip is lost").of_an_opponents_choice(),
        ])],
    ..oracle::MOGG_ASSASSIN
};
