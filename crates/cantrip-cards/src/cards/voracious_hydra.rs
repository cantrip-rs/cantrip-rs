use cantrip_api::*;
use cantrip_mechanics::{double, effects, fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on this creature" (CR 701.10e): put as many more as it has as the ability resolves. It
/// does nothing if the Hydra has left the battlefield (counters can't be put on it there).
fn double_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::permanent(g, item.object) {
        double::counters(g, &[item.object], CounterKind::PlusOne);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(double_counters, "Double the number of +1/+1 counters on this creature."),
    mode(fight::this_fights_first_target, "This creature fights target creature you don't control.").targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
]);

/// "This creature enters with X +1/+1 counters on it" (CR 107.3m, 614.1c), and a modal enters ability: a mode whose target
/// has no legal choice can't be chosen (CR 700.2a), and the other mode's fight does nothing with the source gone (CR 701.14b).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Double the number of +1/+1 counters on this creature.\n\u{2022} This creature fights target creature you don't control.",
    )],
    ..oracle::VORACIOUS_HYDRA
};
