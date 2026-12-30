use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Remove three quest counters from this enchantment and sacrifice it: You gain 8 life." (CR 602.2b, 701.21a): the counters and
/// the sacrifice are the cost, paid on activation, so the life is gained whatever the enchantment had been doing since.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Landfall \u{2014} Whenever a land you control enters, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 3).and(SACRIFICE_THIS),
            |g, item| {
                g.gain_life(item.controller, 8);
                Ok(())
            },
            "Remove three quest counters from this enchantment and sacrifice it: You gain 8 life.",
        ),
    ],
    ..oracle::SUNSPRING_EXPEDITION
};
