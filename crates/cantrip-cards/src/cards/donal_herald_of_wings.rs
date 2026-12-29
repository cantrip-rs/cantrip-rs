use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy the spell?", "The copy is a 1/1 Spirit in addition to its other types  ·  only once each turn", "Copy it", "Don't");

/// "Whenever you cast a nonlegendary creature spell with flying" (CR 603.2, 601.2i): read as the spell stands on the stack, and not at
/// all once its controller has chosen to copy a spell with this ability this turn (CR 603.2h).
fn you_cast_a_nonlegendary_creature_spell_with_flying(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, me, event)?;
    let spell = q.chars(fired.subject.object()?);
    (!spell.supertypes.legendary && spell.has(Keyword::Flying) && !done_this_turn(q, me)).then_some(fired)
}

/// "You may copy it, except the copy is a 1/1 Spirit in addition to its other types. Do this only once each turn." (CR 707.9b, 707.10):
/// spent only by a yes, and an ability already on the stack by then does nothing (CR 603.2h). The size and the type are the copy's
/// copiable values, so the token it becomes, and a copy of that token, have them (CR 707.10f).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    let values = g.copiable_values(spell).sized(1, 1).with_subtype(spirit);
    g.copy_spell_as(spell, item.controller, false, values)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_nonlegendary_creature_spell_with_flying),
        copy_it,
        "Whenever you cast a nonlegendary creature spell with flying, you may copy it, except the copy is a 1/1 Spirit in addition to its other types. Do this only once each turn. (The copy becomes a token.)",
    )],
    ..oracle::DONAL_HERALD_OF_WINGS
};
