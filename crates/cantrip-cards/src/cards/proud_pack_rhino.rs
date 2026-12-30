use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

static MODES: ModalDef = modes(&[
    mode(
        effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>,
        "Put a shield counter on target permanent. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)",
    )
    .targets(&[targets::PERMANENT]),
    mode(
        effects::proliferate,
        "Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODES,
        "When this creature enters, choose one —\n• Put a shield counter on target permanent. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)\n• Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::PROUD_PACK_RHINO
};
