use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "PayEnergyCost",
    "pay eight energy?",
    "Untap all creatures you control, and after this phase, there is an additional combat phase",
    "Pay 8 energy",
    "Don't pay",
)
.amount(8);

/// "You get {E}{E}, then you may pay eight {E}. If you pay, untap all creatures you control, and after this phase, there is an
/// additional combat phase" (CR 107.14, 500.8): the two just got count towards the eight, and a player without all eight is not
/// asked (CR 118.3).
fn get_two_energy_then_may_pay_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.change_energy(you, 2);
    if g.state().player(you).energy() < 8 || !effects::ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.pay_energy(you, 8);
    effects::untap_all_creatures_you_control(g, item)?;
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        get_two_energy_then_may_pay_eight,
        "Whenever this creature attacks, you get {E}{E}, then you may pay eight {E}. If you pay, untap all creatures you control, and after this phase, there is an additional combat phase.",
    )],
    ..oracle::LIGHTNING_RUNNER
};
