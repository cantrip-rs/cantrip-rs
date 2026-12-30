use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "If this artifact has fewer than three charge counters on it" (CR 603.4), asked as the ability triggers and as it resolves.
fn fewer_than_three_charge_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Charge) < 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Whenever you cast an instant or sorcery spell, if this artifact has fewer than three charge counters on it, put a charge counter on it.",
        )
        .condition(fewer_than_three_charge_counters),
        ability(
            remove_counters(CounterKind::Charge, 3),
            delayed::watch_for_the_next::<0>,
            "Remove three charge counters from this artifact: When you next cast an instant or sorcery spell this turn, copy it and you may choose new targets for the copy.",
        ),
    ],
    delayed: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        copy::copy_the_cast_spell,
        "When you next cast an instant or sorcery spell this turn, copy it and you may choose new targets for the copy.",
    )],
    ..oracle::ADAPTIVE_TRAINING_POST
};
