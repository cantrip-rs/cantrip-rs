use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If this creature has fewer than three +1/+1 counters on it" (CR 603.4): an intervening "if", asked as the spell is cast
/// and again as the ability resolves (the rulings).
fn fewer_than_three_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::PlusOne) < 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::plus_one_counter_on_this,
            "Whenever you cast a red spell, if this creature has fewer than three +1/+1 counters on it, put a +1/+1 counter on this creature.",
        )
        .condition(fewer_than_three_counters),
        // "Remove three +1/+1 counters from this creature: Add {R}{R}{R}." A mana ability (CR 605.1a).
        mana_ability(remove_counters(CounterKind::PlusOne, 3), add_n(Mana::R, 3), "Remove three +1/+1 counters from this creature: Add {R}{R}{R}."),
    ],
    ..oracle::RUNAWAY_STEAM_KIN
};
