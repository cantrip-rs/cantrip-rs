use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on a creature you control" (CR 122.6, 603.2c): put by anyone's effect, on a
/// permanent that was a creature as they were put (the event's `types`, never a card in another zone) under this ability's
/// controller's control - one entering with them included (CR 122.6, the ruling). The number is the event's: as many as the
/// replacement effects left (CR 614.1a), doubled ones counted. The core records one event for the +1/+1 counters put on one
/// creature at once, so each creature is a trigger of its own: counters put on two creatures at once trigger it twice, each
/// with its own number (CR 603.2c).
fn plus_one_counters_put_on_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, amount, types, .. }
            if types.has(CardType::Creature) && q.controller(*object) == me.controller =>
        {
            Some(Fired { subject: Target::Object(*object), data: [*amount as u32, 0] })
        }
        _ => None,
    }
}

/// "Put that many growth counters on this enchantment." (CR 122.1): none once it has left the battlefield, as a new object it
/// is another (CR 400.7).
fn that_many_growth_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Growth, item.data[0] as i32);
    Ok(())
}

/// "If this enchantment has twenty or more growth counters on it": the intervening "if", read as the upkeep begins and again as
/// the ability resolves (CR 603.4) - on the enchantment as it last existed on the battlefield if it has left (the ruling, as
/// CR 608.2h reads a source that has left), so counters removed in response stop it and its leaving does not.
fn twenty_growth_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Growth) >= 20
}

/// "You win the game." (CR 104.2b).
fn win_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.win_game(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}{U}"), effects::plus_one_counter_on_target, "{1}{G}{U}: Put a +1/+1 counter on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::COUNTERS, plus_one_counters_put_on_a_creature_you_control),
            that_many_growth_counters,
            "Whenever one or more +1/+1 counters are put on a creature you control, put that many growth counters on this enchantment.",
        ),
        triggered(
            YOUR_UPKEEP,
            win_the_game,
            "At the beginning of your upkeep, if this enchantment has twenty or more growth counters on it, you win the game.",
        )
        .condition(twenty_growth_counters),
    ],
    ..oracle::SIMIC_ASCENDANCY
};
