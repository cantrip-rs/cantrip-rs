use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "The number of counters among permanents you control" (CR 122.1): counters of every kind, asked as the target is chosen and again as
/// the ability resolves (CR 608.2b).
fn counters_among_permanents_you_control(q: &dyn Query, player: PlayerId) -> u32 {
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == player)
        .map(|&id| CounterKind::ALL.iter().map(|&kind| q.obj(id).counters(kind).max(0) as u32).sum::<u32>())
        .sum()
}

/// "Target creature with mana value less than or equal to the number of counters among permanents you control" (CR 202.3).
fn creature_with_mana_value_at_most_the_counters_you_control(q: &dyn Query, me: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    q.state().battlefield().contains(&id)
        && q.chars(id).is(CardType::Creature)
        && q.mana_value(id) <= counters_among_permanents_you_control(q, me.controller)
}

/// "Put two +1/+1 counters on target creature. When you do, ..." (CR 603.12): the reflexive ability triggers only if counters were put on
/// the creature this way (the ruling), and its own target is chosen then.
fn two_counters_then_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let before = g.obj(creature).counters(CounterKind::PlusOne);
    g.add_counters(creature, CounterKind::PlusOne, 2);
    if g.obj(creature).counters(CounterKind::PlusOne) > before {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

/// "You gain 3 life and each opponent loses 3 life."
fn gain_three_and_each_opponent_loses_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 3)?;
    g.each_opponent_loses_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            two_counters_then_when_you_do,
            "When this creature enters, put two +1/+1 counters on target creature. When you do, destroy up to one target creature with mana value less than or equal to the number of counters among permanents you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{2}, {T}").and(SACRIFICE_THIS),
            gain_three_and_each_opponent_loses_three,
            "{2}, {T}, Sacrifice this creature: You gain 3 life and each opponent loses 3 life.",
        ),
    ],
    // The reflexive "when you do" trigger (the card's delayed ability 0): its target is chosen as it goes on the stack.
    delayed: &[delayed_trigger(
        effects::destroy_first_target,
        "When you do, destroy up to one target creature with mana value less than or equal to the number of counters among permanents you control.",
    )
    .targets(&[up_to_one(creature_with_mana_value_at_most_the_counters_you_control)])],
    ..oracle::DIMENSION_X_PIZZASAUR
};
