use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Gain control of it until the end of your next turn" (CR 611.2a, 613.1b): the chosen creature, which the caster controls
/// through the end of their next turn. A target that is no longer legal makes the spell do nothing (CR 608.2b).
fn gain_control_until_the_end_of_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfNextTurnOf(item.controller));
    Ok(())
}

/// "Choose target creature an opponent controls, then roll a d20": the roll (CR 706) picks the one effect that applies.
fn roll_for_power_of_persuasion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::return_first_target_to_hand(g, item),
        10..=19 => library::owner_puts_first_target_on_top_or_bottom(g, item),
        20 => gain_control_until_the_end_of_your_next_turn(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], roll_for_power_of_persuasion),
    ..oracle::POWER_OF_PERSUASION
};
