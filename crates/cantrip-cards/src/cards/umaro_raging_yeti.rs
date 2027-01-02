use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Other creatures you control get +3/+0 and gain trample until end of turn." The creatures there as it resolves, not Umaro (CR 611.2c).
fn other_creatures_get_three_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 3, 0, &[Keyword::Trample]);
    Ok(())
}

/// "Discard your hand, then draw four cards." (CR 701.9, 121.1).
fn discard_hand_then_draw_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 4)
}

/// "Umaro deals 5 damage to any target." The damage is dealt by Umaro (CR 120.3).
fn five_damage_to_any_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 5);
    Ok(())
}

/// "At the beginning of combat on your turn, choose one at random": the game picks one of the three modes as the trigger goes on the
/// stack, each as likely as another, and asks no player (CR 603.3c, 700.2b). Only the damage mode has a target (CR 603.3d).
static MODAL: ModalDef = modes(&[
    mode(other_creatures_get_three_and_trample, "Other creatures you control get +3/+0 and gain trample until end of turn."),
    mode(discard_hand_then_draw_four, "Discard your hand, then draw four cards."),
    mode(five_damage_to_any_target, "Umaro deals 5 damage to any target.").targets(&[targets::ANY]),
])
.chosen_at_random();

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose one at random \u{2014}\n\u{2022} Other creatures you control get +3/+0 and gain trample until end of turn.\n\u{2022} Discard your hand, then draw four cards.\n\u{2022} Umaro deals 5 damage to any target.",
    )],
    ..oracle::UMARO_RAGING_YETI
};
