use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, effects, triggers};
use cantrip_oracle as oracle;

/// "ED-E My Love — Whenever you attack, if the number of attacking creatures is greater than the number of quest counters on
/// ED-E, put a quest counter on it." The intervening "if" (CR 603.4) is asked as the attack is declared and again as the
/// ability resolves; a counter goes on ED-E itself, and nothing if it has left the battlefield by then.
fn more_attackers_than_quest_counters(q: &dyn Query, asker: &Asker) -> bool {
    attacking_creatures(q) > q.obj(asker.source).counters(CounterKind::Quest) as usize
}

/// "Draw a card, then draw an additional card for each quest counter on ED-E": ED-E is sacrificed as the cost is paid, so
/// its counters are read as it last was on the battlefield (CR 608.2h), then the first card is drawn before the rest.
fn draw_one_then_one_per_quest_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let quest = g.obj(item.object).counters(CounterKind::Quest) as u32;
    effects::draw(g, item, 1)?;
    effects::draw(g, item, quest)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ATTACK, effects::counters_on_self::<{ CounterKind::Quest as usize }, 1>, "ED-E My Love — Whenever you attack, if the number of attacking creatures is greater than the number of quest counters on ED-E, put a quest counter on it.")
            .condition(more_attackers_than_quest_counters),
        ability(
            cost("{2}").and(SACRIFICE_THIS),
            draw_one_then_one_per_quest_counter,
            "{2}, Sacrifice ED-E: Draw a card, then draw an additional card for each quest counter on ED-E.",
        ),
    ],
    ..oracle::ED_E_LONESOME_EYEBOT
};
