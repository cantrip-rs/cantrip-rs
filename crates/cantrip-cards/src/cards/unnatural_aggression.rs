use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{devoid, fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control fights target creature an opponent controls. If the creature an opponent controls would die this turn,
/// exile it instead." (CR 701.14, 614.1a, 608.2b): the replacement is about the opponent's creature while it is a legal target, whether
/// or not the fight happens (the rulings), and is there before the fight's damage can kill it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(prey) = targets::object(g, item, 1) {
        exile_if_it_would_die(g, item, 0, prey);
    }
    fight::targets_fight(g, item, 0, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If the creature an opponent controls would die this turn, exile it instead.")],
    ..oracle::UNNATURAL_AGGRESSION
};
