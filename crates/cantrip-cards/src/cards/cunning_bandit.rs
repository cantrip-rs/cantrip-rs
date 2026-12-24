use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn" (CR 613.1b, 611.2a): the creature's control changes for the rest of the
/// turn and nothing else (no untap, no haste), as Azamuki's ability says only that. A target no longer legal, and nothing happens
/// (CR 608.2b).
fn gain_control_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    Ok(())
}

/// Azamuki, Treachery Incarnate, the flipped half (CR 710.1b).
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        remove_counters(CounterKind::Ki, 1),
        gain_control_until_end_of_turn,
        "Remove a ki counter from Azamuki: Gain control of target creature until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::AZAMUKI_TREACHERY_INCARNATE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            effects::may_flip_this,
            "At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.",
        )
        .condition(effects::two_or_more_counters_on_this::<{ CounterKind::Ki as usize }>),
    ],
    flip: Some(&FLIPPED),
    ..oracle::CUNNING_BANDIT
};
