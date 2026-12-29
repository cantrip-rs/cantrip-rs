use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{damage_target, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Bouncer's Beatdown deals X damage to target creature or planeswalker, where X is the greatest power among creatures you
/// control. If that creature or planeswalker would die this turn, exile it instead." X is read as the spell resolves (CR 608.2h),
/// 0 if you control no creature or it would be negative (CR 107.1b). The second sentence is about the target, dealt damage or not.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let x = greatest_power::among_creatures_you_control(&*g, item.controller).max(0) as u32;
    damage_target(g, item, 0, x);
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, target);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect),
    own_cost_changes: &[targets::less_if_it_targets_color::<2, { Color::Black as u8 }>],
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature or planeswalker would die this turn, exile it instead.")],
    ..oracle::BOUNCERS_BEATDOWN
};
