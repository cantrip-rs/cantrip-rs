use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature that player controls without an odor counter on it" (CR 115.1, 122.1).
fn creature_that_does_not_smell(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id)
        && q.chars(id).is(CardType::Creature)
        && q.obj(id).counters(CounterKind::Odor) == 0)
}

/// "Put an odor counter on [each]. Each of those creatures has "At the beginning of your upkeep, you lose 2 life" for as long as it
/// has an odor counter on it" (CR 122.1, 611.2b): for good, whether Olinda stays or not, until its last odor counter goes; a
/// creature no counter could be put on has it for no time.
fn leave_an_odor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let odors: Vec<(ObjectId, CounterKind, i32)> = creatures.iter().map(|&creature| (creature, CounterKind::Odor, 1)).collect();
    g.add_counters_together(&odors);
    let smell = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, smell, Duration::WhileCounter(CounterKind::Odor));
        }
    });
    Ok(())
}

/// "You lose 2 life" (CR 119.3): the creature's controller.
fn lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            leave_an_odor,
            "Whenever Olinda enters or attacks, for each opponent, put an odor counter on up to one target creature that player controls without an odor counter on it. Each of those creatures has \"At the beginning of your upkeep, you lose 2 life\" for as long as it has an odor counter on it. (They continue to smell after Olinda has left the battlefield.)",
        )
        .targets(&[target(creature_that_does_not_smell).between(0, TargetSpec::EACH_OPPONENT).labelled("Creature {player} controls to put an odor counter on")]),
    ],
    delayed: &[triggered(triggers::YOUR_UPKEEP, lose_two, "At the beginning of your upkeep, you lose 2 life.")],
    ..oracle::OLINDA_THE_OBLIVIOUS
};
