use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            delayed::return_it_at_next_end_step_and_skip_next_draw_step,
            "When this creature dies, return it to the battlefield under its owner's control at the beginning of the next end step and you skip your next draw step.",
        ),
        ability(cost("{4}{R}"), effects::exile_this, "{4}{R}: Exile this creature."),
    ],
    delayed: &[delayed::RETURN_IT_TO_THE_BATTLEFIELD],
    ..oracle::MOLTEN_FIREBIRD
};
