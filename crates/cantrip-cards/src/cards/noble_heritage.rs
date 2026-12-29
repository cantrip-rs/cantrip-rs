use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, statics, triggers};
use cantrip_oracle as oracle;

/// "Each player may put two +1/+1 counters on a creature they control. For each opponent who does, you gain protection from that
/// player until your next turn." (CR 101.4, 101.4b, 118.12, 702.16k, 611.2a): each player in turn order from the active player
/// chooses one of their creatures or none, not a target - one that can't have the counters put on it is no choice (CR 614.17b) - and
/// each puts their own counters, all at once (CR 122.6); then "you" - the controller of
/// the commander, whose ability this is - gain protection from each opponent who chose to. It is the player's protection alone,
/// not their permanents' (the ruling).
fn each_player_may_then_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut puts: Vec<(PlayerId, ObjectId, CounterKind, i32)> = Vec::new();
    let mut did: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let theirs: Vec<ObjectId> = g
            .permanents_of(player)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature) && !g.counters_banned(id, player, CounterKind::PlusOne))
            .collect();
        let one = select::cards(select::up_to(1)).called("creature");
        for creature in choose::select(g, player, item.object, Purpose::PutCounters(CounterKind::PlusOne, 2), theirs, one)? {
            puts.push((player, creature, CounterKind::PlusOne, 2));
            did.push(player);
        }
        Ok(())
    })?;
    g.add_counters_together_by(&puts);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(you).filter(|player| did.contains(player)).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.add_player_effect(you, item.object, EffectKind::PlayerProtectionFromPlayer(opponent), Duration::UntilNextTurnOf(you));
        }
    });
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        each_player_may_then_protection,
        "When this creature enters and at the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. For each opponent who does, you gain protection from that player until your next turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"When this creature enters and at the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. For each opponent who does, you gain protection from that player until your next turn.\"",
    )],
    ..oracle::NOBLE_HERITAGE
};
