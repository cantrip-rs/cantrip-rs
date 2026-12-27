use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The mode is chosen as the ability goes on the stack (CR 700.2a, 603.3c): a counter mode targets a creature, and proliferate
/// targets nothing, choosing any number of permanents and players with a counter (CR 701.34a).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counters_on_target::<1>, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    mode(effects::proliferate, "Proliferate."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014} Put a +1/+1 counter on target creature; or proliferate.",
    )],
    ..oracle::POLLENBRIGHT_DRUID
};
