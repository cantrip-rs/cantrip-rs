use cantrip_api::pay::{Act, Does, PayRule, Take, What, Zones};
use cantrip_api::*;
use cantrip_mechanics::{counters, effects};
use cantrip_oracle as oracle;

/// "Remove all elixir counters from this artifact" as a cost (CR 118.3, 122.1): every one there is, with no number to announce.
/// With none on it the cost removes none, and is paid.
static REMOVE_ALL_ELIXIR_COUNTERS: PayRule = PayRule {
    does: Does::new(Act::RemoveCounters, Zones::NONE, Zones::NONE).to(What::Source),
    takes: |q, p| Take::given(Some(p.asker.source).filter(|&bottle| is_live(q, bottle))),
    pay: |g, _, given| {
        for &bottle in given {
            let all = g.obj(bottle).counters(CounterKind::Elixir);
            g.remove_counters(bottle, CounterKind::Elixir, all);
        }
        Ok(Some(given.to_vec()))
    },
    words: |_, _| "Remove all elixir counters".into(),
    ..PayRule::NOTHING
};

/// "You gain 2 life for each elixir counter removed this way" (CR 119.3): one gain, of twice the counters there were as the
/// ability was activated (`counted_by`), all of which its cost removed.
fn gain_two_for_each_counter_removed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2 * item.counted as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}, {T}"),
            effects::counters_on_self::<{ CounterKind::Elixir as usize }, 1>,
            "{3}, {T}: Put an elixir counter on this artifact.",
        ),
        ability(
            TAP.and(part(&REMOVE_ALL_ELIXIR_COUNTERS, 1)),
            gain_two_for_each_counter_removed,
            "{T}, Remove all elixir counters from this artifact: You gain 2 life for each elixir counter removed this way.",
        )
        .counted_by(counters::on_this::<{ CounterKind::Elixir as usize }>),
    ],
    ..oracle::ESSENCE_BOTTLE
};
