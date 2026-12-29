use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): a mode with no legal target can't be chosen (CR 700.2b), and with neither the ability is removed
/// (CR 603.3c).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target artifact creature.").targets(&[targets::ARTIFACT_CREATURE]),
    mode(counters::one_on_each_target::<{ CounterKind::Charge as usize }>, "Put a charge counter on target noncreature artifact.")
        .targets(&[targets::NONCREATURE_ARTIFACT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        YOUR_UPKEEP,
        &MODAL,
        "At the beginning of your upkeep, choose one \u{2014}\n\u{2022} Put a +1/+1 counter on target artifact creature.\n\u{2022} Put a charge counter on target noncreature artifact.",
    )],
    ..oracle::ENERGY_CHAMBER
};
