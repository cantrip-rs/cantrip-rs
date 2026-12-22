use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw a card for each verse counter on this enchantment. If it had seven or more verse counters on it, take an extra turn after
/// this one" (CR 121.2, 500.7): both read the counters it had as it last existed on the battlefield (CR 608.2h).
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse).max(0) as u32;
    g.draw(item.controller, verses);
    if verses >= 7 {
        g.add_extra_turns(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SCRY,
            effects::counters_on_self::<{ CounterKind::Verse as usize }, 1>,
            "Whenever you scry, put a verse counter on this enchantment.",
        ),
        ability(
            cost("{4}{U}{U}").and(EXILE_THIS),
            call,
            "{4}{U}{U}, Exile this enchantment: Draw a card for each verse counter on this enchantment. If it had seven or more verse counters on it, take an extra turn after this one. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::LOST_ISLE_CALLING
};
