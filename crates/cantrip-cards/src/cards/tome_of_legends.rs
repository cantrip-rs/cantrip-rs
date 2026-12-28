use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This artifact enters with a page counter on it." (CR 614.1c)
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Page as usize }>),
    abilities: &[
        triggered(
            triggers::YOUR_COMMANDER_ENTERS_OR_ATTACKS,
            effects::counters_on_self::<{ CounterKind::Page as usize }, 1>,
            "Whenever your commander enters or attacks, put a page counter on this artifact.",
        ),
        ability(
            cost("{1}, {T}").and(remove_counters(CounterKind::Page, 1)),
            |g, item| effects::draw(g, item, 1),
            "{1}, {T}, Remove a page counter from this artifact: Draw a card.",
        ),
    ],
    ..oracle::TOME_OF_LEGENDS
};
