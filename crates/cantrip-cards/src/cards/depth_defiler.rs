use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

const KICKER: ManaCost = mana("{C}");

/// "Target player draws two cards, then discards a card" (CR 121.1, 701.9a).
fn target_player_draws_two_then_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_then_discards(g, item, 0, 2, 1)
}

/// "Choose one. If it was kicked, choose both instead" (CR 603.3c, 700.2b): the modes are chosen as the ability is put on the stack.
static CHOICE: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
    mode(target_player_draws_two_then_discards, "Target player draws two cards, then discards a card.").targets(&[targets::PLAYER]),
])
.when_paid(2, 2);

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    kicker: kicker(KICKER),
    abilities: &[modal_triggered(CAST_THIS_SPELL, &CHOICE, "When you cast this spell, choose one. If it was kicked, choose both instead.")],
    ..oracle::DEPTH_DEFILER
};
