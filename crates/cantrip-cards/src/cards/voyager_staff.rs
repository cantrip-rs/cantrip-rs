use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. Return the exiled card to the battlefield under its owner's control at the beginning of the next end
/// step." (CR 603.7, 701.13): activated during an end step, the next one is the following turn's; a token ceases to exist and does
/// not return (the card's ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        delayed::exile_target_then_return_at_next_end_step_0,
        "{2}, Sacrifice this artifact: Exile target creature. Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::VOYAGER_STAFF
};
