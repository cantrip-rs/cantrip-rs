use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

const FACE_DOWN_CREATURE_YOU_CONTROL: TargetSpec = target(|q, asker, t| {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).face_down && q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller)
});

/// "Turn target face-down creature you control face up. At the beginning of the next end step, sacrifice it" (CR 708.8, 603.7): the
/// permanent is the same object face up, so the delayed ability finds it; one that can't be turned up (CR 701.40g) is sacrificed too.
fn turn_up_and_sacrifice_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::turn_first_target_face_up(g, item)?;
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        turn_up_and_sacrifice_later,
        "{T}: Turn target face-down creature you control face up. At the beginning of the next end step, sacrifice it.",
    )
    .targets(&[FACE_DOWN_CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "At the beginning of the next end step, sacrifice it.")],
    ..oracle::SKIRK_ALARMIST
};
