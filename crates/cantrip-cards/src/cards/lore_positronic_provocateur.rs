use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Surveil 2." (CR 701.25a).
fn surveil_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 2)
}

/// "When Lore enters, choose one —" (CR 603.6a, 700.2b). Each mode uses the shared effect and target rules.
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets_and_cant_be_blocked_this_turn::<1, 0>, "Target creature gets +1/+0 until end of turn and can't be blocked this turn.").targets(&[targets::CREATURE]),
    mode(surveil_two, "Surveil 2."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When Lore enters, choose one — target creature gets +1/+0 until end of turn and can't be blocked this turn; or surveil 2.",
    )],
    ..oracle::LORE_POSITRONIC_PROVOCATEUR
};
