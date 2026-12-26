use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ENTERS, YOUR_END_STEP}};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, sacrifice this creature unless you pay {E}{E}." (CR 603.2, 118.12a, 701.21a): the controller
/// pays two energy as the trigger resolves, or the creature is sacrificed.
fn sacrifice_unless_pay_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, Cost::pay_energy(2))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(YOUR_END_STEP, sacrifice_unless_pay_two_energy, "At the beginning of your end step, sacrifice this creature unless you pay {E}{E}."),
    ],
    ..oracle::LATHNU_HELLION
};
