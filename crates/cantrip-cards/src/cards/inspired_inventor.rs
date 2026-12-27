use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one — • You get {E}{E}{E} (three energy counters). • Put a +1/+1 counter on target creature.
/// • Create a 1/1 colorless Servo artifact creature token." (CR 603.6a, 700.2): each mode is carried out as printed; only the counter
/// mode has a target (CR 700.2c), chosen as the trigger is put on the stack.
static MODAL: ModalDef = modes(&[
    mode(effects::you_get_energy::<3>, "You get {E}{E}{E} (three energy counters)."),
    mode(effects::plus_one_counter_on_target, "Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    mode(tokens::create_a_servo, "Create a 1/1 colorless Servo artifact creature token."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} You get {E}{E}{E} (three energy counters).\n\u{2022} Put a +1/+1 counter on target creature.\n\u{2022} Create a 1/1 colorless Servo artifact creature token.",
    )],
    ..oracle::INSPIRED_INVENTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];
