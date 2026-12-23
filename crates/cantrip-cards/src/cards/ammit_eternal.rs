use cantrip_api::*;
use cantrip_mechanics::{afflict, effects, triggers};
use cantrip_oracle as oracle;

/// "Remove all -1/-1 counters from it" (CR 122.1): only that kind; counters of other kinds stay.
fn remove_all_minus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::MinusOne);
    g.remove_counters(item.object, CounterKind::MinusOne, counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<3>("Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
            effects::counters_on_self::<{ CounterKind::MinusOne as usize }, 1>,
            "Whenever an opponent casts a spell, put a -1/-1 counter on this creature.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            remove_all_minus_one_counters,
            "Whenever this creature deals combat damage to a player, remove all -1/-1 counters from it.",
        ),
    ],
    ..oracle::AMMIT_ETERNAL
};
