use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, choose one — You gain 2 life; Surveil 1; Each opponent loses 1 life." The mode is chosen as
/// the trigger goes on the stack (CR 700.2b), and each mode does what it says when the ability resolves.
static MODES: ModalDef = modes(&[
    mode(effects::gain_life_amount::<2>, "You gain 2 life."),
    mode(|g, item| effects::surveil(g, item, 1), "Surveil 1."),
    mode(effects::each_opponent_loses_1_life, "Each opponent loses 1 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOUR_UPKEEP,
        &MODES,
        "At the beginning of your upkeep, choose one \u{2014}\n\u{2022} You gain 2 life.\n\u{2022} Surveil 1.\n\u{2022} Each opponent loses 1 life.",
    )],
    ..oracle::ETHERWROUGHT_PAGE
};
