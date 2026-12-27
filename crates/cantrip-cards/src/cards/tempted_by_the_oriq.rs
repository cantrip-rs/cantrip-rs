use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "... target creature or planeswalker that player controls with mana value 3 or less" in a slot of "for each opponent" (CR 601.2c,
/// 115.1, 202.3): a slot for each opponent, in seat order, of a creature or planeswalker that opponent controls.
fn small_creature_or_planeswalker_the_slots_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && q.mana_value(id) <= 3)
}

const FOR_EACH_OPPONENT: TargetSpec = target(small_creature_or_planeswalker_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Creature or planeswalker {player} controls with mana value 3 or less");

/// "For each opponent, gain control of up to one target creature or planeswalker that player controls with mana value 3 or less."
/// (CR 613.1b, 608.2b, 611.2a): each target still legal is taken, all at once, and with no duration stated the control lasts until the
/// end of the game (`gain_control_of_targets_for_good`).
pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], effects::gain_control_of_targets_for_good), ..oracle::TEMPTED_BY_THE_ORIQ };
