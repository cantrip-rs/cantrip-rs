use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{counter_target, spell_mastery, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy the spell countered this way?", "You may choose new targets for the copy", "Copy it", "Don't");

/// "Target instant or sorcery spell that targets you" (CR 115.1): one of the spell's targets is this spell's controller, asked as it is
/// cast and again as it resolves (CR 608.2b).
fn instant_or_sorcery_spell_that_targets_you(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t)
        && matches!(t, Target::Object(spell) if q.state().stack.iter()
            .any(|i| i.kind == StackKind::Spell && i.object == spell && q.state().targets(i).contains(&Target::Player(asker.controller))))
}

/// "Counter target instant or sorcery spell that targets you. Spell mastery - If there are two or more instant and/or sorcery cards in
/// your graveyard, you may copy the spell countered this way. You may choose new targets for the copy." (CR 701.6a, 207.2c, 707.10c): the
/// cards are counted once the spell has been countered, this one still on the stack and not among them. A spell that can't be countered
/// stays, and is not "countered this way" (the ruling); one countered is copied as it last was on the stack (CR 608.2h).
fn counter_it_then_may_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = counter_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if g.obj(spell).zone.is(ZoneKind::Stack) && g.obj(spell).became.is_none() {
        return Ok(());
    }
    if spell_mastery(g, item.controller) && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.copy_spell(spell, item.controller, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(instant_or_sorcery_spell_that_targets_you)], counter_it_then_may_copy_it),
    ..oracle::PSYCHIC_REBUTTAL
};
