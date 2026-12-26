use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<2, 0>, "Target creature gets +2/+0 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::first_target_cant_block_this_turn, "Target creature can't block this turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        LANDFALL,
        &MODAL,
        "Landfall \u{2014} Whenever a land you control enters, choose one \u{2014}\n\u{2022} Target creature gets +2/+0 until end of turn.\n\u{2022} Target creature can't block this turn.",
    )],
    ..oracle::RETREAT_TO_VALAKUT
};
