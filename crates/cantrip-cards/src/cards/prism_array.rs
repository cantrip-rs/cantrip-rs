use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(|g, entering| spent::enters_with_a_counter_for_each_color_spent(g, entering, CounterKind::Crystal)),
    abilities: &[
        ability(remove_counters(CounterKind::Crystal, 1), effects::tap_targets, "Remove a crystal counter from this enchantment: Tap target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{W}{U}{B}{R}{G}"), |g, item| effects::scry(g, item, 3), "{W}{U}{B}{R}{G}: Scry 3."),
    ],
    ..oracle::PRISM_ARRAY
};
