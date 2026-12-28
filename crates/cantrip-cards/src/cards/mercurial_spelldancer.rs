use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "RemoveTwoOilCounters",
    "remove two oil counters from it?",
    "When you do, the next instant or sorcery spell you cast this turn is copied",
    "Remove them",
    "Keep them",
);

/// "You may remove two oil counters from it. If you do, when you next cast an instant or sorcery spell this turn, copy that spell"
/// (CR 603.7b, 122.1): not offered with fewer than two oil counters on it, or once it has left the battlefield (CR 400.7). The
/// counters off, the delayed ability waits for its controller's next instant or sorcery spell.
fn remove_two_oil_then_watch_for_the_next(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    if !cantrip_mechanics::targets::permanent(g, me) || g.obj(me).counters(CounterKind::Oil) < 2 {
        return Ok(());
    }
    if !effects::ask_may(g, item.controller, me, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.remove_counters(me, CounterKind::Oil, 2);
    delayed::watch_for_the_next::<0>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever you cast a noncreature spell, put an oil counter on this creature.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            remove_two_oil_then_watch_for_the_next,
            "Whenever this creature deals combat damage to a player, you may remove two oil counters from it. If you do, when you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
        ),
    ],
    delayed: &[copy::COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST],
    ..oracle::MERCURIAL_SPELLDANCER
};
