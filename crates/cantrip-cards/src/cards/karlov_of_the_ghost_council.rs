use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, effects::two_plus_one_counters_on_this, "Whenever you gain life, put two +1/+1 counters on Karlov."),
        ability(
            cost("{W}{B}").and(remove_counters(CounterKind::PlusOne, 6)),
            effects::exile_first_target,
            "{W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::KARLOV_OF_THE_GHOST_COUNCIL
};
