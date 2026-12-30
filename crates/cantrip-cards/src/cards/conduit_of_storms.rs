use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers::{EACH_OF_YOUR_MAIN_PHASES, THIS_ATTACKS}};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        delayed::watch_for_the_next::<0>,
        "Whenever this creature attacks, add {C}{C} at the beginning of your next main phase this turn.",
    )],
    delayed: &[triggered(EACH_OF_YOUR_MAIN_PHASES, effects::add_colorless::<2>, "add {C}{C} at the beginning of your next main phase this turn.").produces_mana()],
    ..oracle::CONDUIT_OF_EMRAKUL
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            delayed::watch_for_the_next::<0>,
            "Whenever this creature attacks, add {R} at the beginning of your next main phase this turn.",
        ),
        ability(cost("{3}{R}{R}"), effects::transform_self, "{3}{R}{R}: Transform this creature."),
    ],
    delayed: &[triggered(
        EACH_OF_YOUR_MAIN_PHASES,
        effects::add_mana_of_kind::<{ Mana::R as u8 }, 1>,
        "add {R} at the beginning of your next main phase this turn.",
    )
    .produces_mana()],
    back: Some(&BACK),
    ..oracle::CONDUIT_OF_STORMS
};
