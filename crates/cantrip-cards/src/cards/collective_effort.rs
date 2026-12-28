use cantrip_api::*;
use cantrip_mechanics::{effects, escalate, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature target player controls" (CR 122.1, 608.2b): the creatures that player controls
/// as this resolves; nothing if the player is no longer a legal target.
fn counters_on_each_creature_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::counters_on_creatures_you_control(g, player, CounterKind::PlusOne, 1);
    Ok(())
}

/// Escalate (CR 702.120): tap an untapped creature you control for each mode chosen beyond the first; a creature that
/// came that turn may be tapped (ruling 2016-07-13).
const MODES: &[ModeDef] = &[
    mode(effects::destroy_first_target, "Destroy target creature with power 4 or greater.").targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(counters_on_each_creature_target_player_controls, "Put a +1/+1 counter on each creature target player controls.").targets(&[targets::PLAYER]),
];

static MODAL: ModalDef = escalate::modal(MODES, tap_untapped(1, targets::filters::creature));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::COLLECTIVE_EFFORT };
