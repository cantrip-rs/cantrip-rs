use cantrip_api::*;
use cantrip_mechanics::{delayed, exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{W}, {T}"),
            delayed::exile_target_then_return_at_next_end_step_0,
            "{2}{W}, {T}: Exile another target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.",
        )
        .targets(&[targets::OTHER_CREATURE]),
        ability(
            cost("{2}{W}, {T}").and(EXERT),
            exile_target_until_leaves_effect,
            "{2}{W}, {T}, Exert this creature: Exile another target creature until this creature leaves the battlefield. (An exerted creature won't untap during your next untap step.)",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return that card to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::ANGEL_OF_CONDEMNATION
};
