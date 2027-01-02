use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from exile" (CR 603.2), about the spell, which the ability copies.
fn you_cast_a_spell_from_exile_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::you_cast_a_spell_from_exile(q, me, event)?;
    Fired::about(Target::Object(*spell))
}

/// "... copy it. You may choose new targets for the copy. If it's a permanent spell, the copy gains haste and "At the beginning
/// of the end step, sacrifice this permanent."" (CR 707.10).
fn copy_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let gained = AbilityRef::delayed(g.card_id(&CARD), 0);
    copy::copy_spell_whose_permanent_copy_gains_haste_and(g, item.object, spell, item.controller, gained)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_exile_about_it),
        copy_the_spell,
        "Whenever you cast a spell from exile, copy it. You may choose new targets for the copy. If it's a permanent spell, the copy gains haste and \"At the beginning of the end step, sacrifice this permanent.\" (A copy of a permanent spell becomes a token.)",
    )],
    delayed: &[triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this permanent.")],
    ..oracle::NALFESHNEE
};
