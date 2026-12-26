use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        LANDFALL,
        &MODAL,
        "Landfall \u{2014} Whenever a land you control enters, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on target creature.\n\u{2022} You gain 2 life.",
    )],
    ..oracle::RETREAT_TO_KAZANDU
};
