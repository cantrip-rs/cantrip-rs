use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Put a flying counter on target creature you control. Until end of turn, it has base power and toughness 5/5." (CR 122.1,
/// 613.4b, 611.2a): the counter gives flying (CR 122.1b); the base characteristics are set in layer 7b for the turn.
fn double_jump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Flying, 1);
    effects::set_first_target_base_pt::<5, 5>(g, item)
}

pub static DOUBLE_JUMP: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], double_jump),
    ..oracle::DOUBLE_JUMP
};

/// "Target creature you control deals damage equal to its power to target creature an opponent controls." (CR 120.3, 608.2b).
pub static FLYING_KICK: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], fight::first_target_bites_second),
    ..oracle::FLYING_KICK
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&DOUBLE_JUMP, &FLYING_KICK)),
    fuse: true,
    ..oracle::DOUBLE_JUMP_FLYING_KICK
};

pub static EXTRA: &[&CardDef] = &[&DOUBLE_JUMP, &FLYING_KICK];
