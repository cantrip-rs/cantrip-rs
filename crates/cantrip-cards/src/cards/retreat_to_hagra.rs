use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        effects::target_creature_gets_and_gains_deathtouch::<1, 0>,
        "Target creature gets +1/+0 and gains deathtouch until end of turn.",
    )
    .targets(&[targets::CREATURE]),
    mode(effects::each_opponent_loses_1_life_you_gain_1, "Each opponent loses 1 life and you gain 1 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        LANDFALL,
        &MODAL,
        "Landfall \u{2014} Whenever a land you control enters, choose one \u{2014}\n\u{2022} Target creature gets +1/+0 and gains deathtouch until end of turn.\n\u{2022} Each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::RETREAT_TO_HAGRA
};
