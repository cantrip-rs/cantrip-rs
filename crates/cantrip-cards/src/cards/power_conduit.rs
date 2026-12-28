use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(counters::one_on_each_target::<{ CounterKind::Charge as usize }>, "Put a charge counter on target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        TAP.and(remove_counters_among(1, targets::filters::any)),
        &MODAL,
        "{T}, Remove a counter from a permanent you control: Choose one \u{2014} put a charge counter on target artifact; or put a +1/+1 counter on target creature.",
    )],
    ..oracle::POWER_CONDUIT
};
