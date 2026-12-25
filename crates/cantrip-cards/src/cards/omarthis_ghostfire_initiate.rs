use cantrip_api::*;
use cantrip_mechanics::{effects, manifest, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever you put one or more +1/+1 counters on another colorless creature" (CR 122.6, 122.6a, 603.2c): whoever controls that
/// creature, one that enters with them included.
fn you_put_plus_one_counters_on_another_colorless_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_put_plus_one_counters_on_a_creature(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|creature| creature != me.source && q.chars(creature).colors.is_empty()))
}

/// "Manifest a number of cards from the top of your library equal to the number of counters on it" (CR 122.2, 603.10a, 701.40e): the
/// counters of every kind it had as it last was on the battlefield; the cards one at a time.
fn manifest_a_card_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = effects::counters_on(g, item.object) as usize;
    let top = top_of_library(g, item.controller, count);
    manifest::manifest_cards(g, item.controller, &top)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[
        triggered(
            when_asked(EventMask::COUNTERS, you_put_plus_one_counters_on_another_colorless_creature),
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever you put one or more +1/+1 counters on another colorless creature, you may put a +1/+1 counter on Omarthis.",
        )
        .once_per_batch()
        .batch_by_data(),
        triggered(
            triggers::THIS_DIES,
            manifest_a_card_for_each_counter,
            "When Omarthis dies, manifest a number of cards from the top of your library equal to the number of counters on it.",
        ),
    ],
    ..oracle::OMARTHIS_GHOSTFIRE_INITIATE
};
