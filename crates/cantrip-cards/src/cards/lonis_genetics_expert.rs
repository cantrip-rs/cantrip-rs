use cantrip_api::*;
use cantrip_mechanics::{effects, evolve, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on Lonis" (CR 122.6, 603.2c): one trigger per event, carrying the number of
/// counters that event put on it as `data[0]` so the ability can read "that many" (CR 603.2c). Evolve's counter triggers it too.
fn one_or_more_plus_one_counters_on_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, amount, .. } if *object == source => {
            Some(Fired { subject: Target::None, data: [*amount as u32, 0] })
        }
        _ => None,
    }
}

const ONE_OR_MORE_PLUS_ONE_COUNTERS_ON_THIS: Trigger = when(EventMask::COUNTERS, one_or_more_plus_one_counters_on_this);

/// "Investigate that many times" (CR 701.16a): one Clue for each counter the trigger counted, one investigation after another.
fn investigate_that_many_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.data[0] {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(
            ONE_OR_MORE_PLUS_ONE_COUNTERS_ON_THIS,
            investigate_that_many_times,
            "Whenever one or more +1/+1 counters are put on Lonis, investigate that many times.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            effects::plus_one_counters_on_target::<1>,
            "Whenever you sacrifice a Clue, put a +1/+1 counter on another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::LONIS_GENETICS_EXPERT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
