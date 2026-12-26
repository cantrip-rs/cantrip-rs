use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cast this spell while you control your commander": the "while" is part of the trigger event (CR 603.2), judged as the
/// spell is cast and never again, so it is no intervening "if" (CR 603.4) and losing the commander before the ability resolves
/// changes nothing.
fn cast_while_you_control_your_commander(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let fired = triggers::cast_this_spell(q, source, event)?;
    commander::you_control_your_commander(q, &Asker::spell(source, q.controller(source))).then_some(fired)
}

/// "Copy this spell. You may choose a new target for the copy." (CR 707.10, 707.10c)
fn copy_this_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell(item.object, item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    abilities: &[triggered(
        when_this_spell_is_cast(cast_while_you_control_your_commander),
        copy_this_spell,
        "When you cast this spell while you control your commander, copy this spell. You may choose a new target for the copy.",
    )],
    ..oracle::ANCESTRAL_COMMUNION
};
