use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy the spell?", "The copy isn't legendary  ·  only once each turn", "Copy it", "Don't");

/// "Whenever you cast an artifact spell" (CR 603.2), but not at all once its controller has chosen to copy a spell with this ability
/// this turn (CR 603.2h).
fn you_cast_an_artifact_spell_once_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::artifact_spell_you_cast(q, me, event).filter(|_| !done_this_turn(q, me))
}

/// "You may copy it, except the copy isn't legendary. Do this only once each turn." (CR 707.9b, 707.10): spent only by a yes, and an
/// ability already on the stack by then does nothing (CR 603.2h). The copy keeps the spell's targets (an Aura's, CR 707.10).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    let values = g.copiable_values(spell).nonlegendary();
    g.copy_spell_as(spell, item.controller, false, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_artifact_spell_once_each_turn),
        copy_it,
        "Whenever you cast an artifact spell, you may copy it, except the copy isn't legendary. Do this only once each turn. (The copy becomes a token.)",
    )],
    ..oracle::IRON_MAN_BLEEDING_EDGE
};
