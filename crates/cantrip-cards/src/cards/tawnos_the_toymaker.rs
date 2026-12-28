use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const COPY_IT: Question = Question::new("CopySpell", "copy that spell?", "The copy is an artifact too and becomes a token", "Copy it", "Don't copy");

/// "Whenever you cast a Beast or Bird creature spell" (CR 603.2, 601.2i): both creature types are words of this ability's text
/// (CR 612.2), judged on the spell as it is on the stack, which rides along as the subject ("that spell").
fn you_cast_a_beast_or_bird_creature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let chars = q.chars(*spell);
            let words = q.words(me.source);
            (chars.is(CardType::Creature) && (chars.has_subtype(words.subtype(Subtype::Beast)) || chars.has_subtype(words.subtype(Subtype::Bird))))
                .then_some(Fired { subject: Target::Object(*spell), data: [0, 0] })
        }
        _ => None,
    }
}

/// "You may copy it, except the copy is an artifact in addition to its other types." (CR 707.9b, 707.10): the artifact type is
/// part of the copy's copiable values; the copy is not cast, keeps the choices made for the spell, and becomes a token as it
/// resolves (CR 707.10f). A spell that has left the stack is copied as it last was there (CR 608.2h).
fn may_copy_it_as_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&COPY_IT))? {
        let values = g.copiable_values(spell).with_type(CardType::Artifact);
        g.copy_spell_as(spell, item.controller, false, values)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_beast_or_bird_creature_spell),
        may_copy_it_as_an_artifact,
        "Whenever you cast a Beast or Bird creature spell, you may copy it, except the copy is an artifact in addition to its other types.",
    )],
    ..oracle::TAWNOS_THE_TOYMAKER
};
