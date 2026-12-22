use cantrip_api::*;
use cantrip_mechanics::{commander, delayed, effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then it fights target creature an opponent controls. When the creature an
/// opponent controls dies this turn, if you control your commander, you become the monarch." (CR 701.14, 603.7): the opponent's
/// creature is watched from before the fight, whose damage kills it only once the spell has resolved. It is watched even if the
/// first target is illegal and no fight happens.
fn counter_and_fight_and_watch_it_die(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(theirs) = targets::object(g, item, 1) {
        delayed::this_turn(g, item, theirs);
    }
    fight::plus_one_counters_on_first_target_then_it_fights_second::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], counter_and_fight_and_watch_it_die),
    delayed: &[triggered(
        triggers::THIS_DIES,
        effects::become_monarch,
        "When the creature an opponent controls dies this turn, if you control your commander, you become the monarch.",
    )
    .condition(commander::you_control_your_commander)],
    ..oracle::FIGHT_FOR_THE_THRONE
};
