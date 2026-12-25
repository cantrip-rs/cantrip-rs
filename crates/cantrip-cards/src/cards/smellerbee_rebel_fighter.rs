use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, other_creatures_you_control};
use cantrip_mechanics::{attacking_creatures, effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Discard",
    "discard your hand?",
    "If you do, draw cards equal to the number of attacking creatures",
    "Discard, then draw",
    "Keep your hand",
);

/// "Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to the number of attacking creatures" (CR 508.1k,
/// 608.2c-d, 701.9, 121.1): the controller is asked as the trigger resolves. The count is of the creatures attacking then, whoever
/// controls them, taken after the discard; an empty hand may be discarded too and counts as having done it.
fn may_discard_hand_then_draw_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        let attackers = attacking_creatures(&*g);
        g.draw(item.controller, attackers as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_discard_hand_then_draw_attackers,
        "Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to the number of attacking creatures.",
    )],
    statics: &[static_ability(Layer::Ability, other_creatures_you_control, have_haste, "Other creatures you control have haste.")],
    ..oracle::SMELLERBEE_REBEL_FIGHTER
};
