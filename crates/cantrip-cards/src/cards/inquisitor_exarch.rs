use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one" (CR 700.2): one mode, its own target only where it has one (CR 700.2c), in printed
/// order (CR 608.2c). The loss is only for an opponent, never for the controller.
static MODAL: ModalDef = modes(&[
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
    mode(effects::target_player_loses_life::<2>, "Target opponent loses 2 life.").targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} You gain 2 life.\n\u{2022} Target opponent loses 2 life.",
    )],
    ..oracle::INQUISITOR_EXARCH
};
