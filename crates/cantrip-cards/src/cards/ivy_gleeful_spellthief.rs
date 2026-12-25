use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy that spell?", "The copy targets Ivy", "Copy it", "Don't copy");

/// "Whenever a player casts a spell that targets only a single creature other than Ivy" (CR 603.2, 115.1): any player, and any
/// player's creature.
fn spell_aimed_at_only_one_other_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, _, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    (only != me.source && q.chars(only).is(CardType::Creature)).then_some(Target::Object(spell)).and_then(Fired::about)
}

/// "You may copy that spell. The copy targets Ivy." (CR 707.10, 608.2d): not asked where the spell couldn't target Ivy, as no copy
/// would be made (the rulings).
fn may_copy_it_for_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let ivy = Target::Object(item.object);
    if g.things_it_could_target(item.subject).contains(&ivy) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.copy_spell_targeting(spell, item.controller, ivy)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, spell_aimed_at_only_one_other_creature),
        may_copy_it_for_this,
        "Whenever a player casts a spell that targets only a single creature other than Ivy, you may copy that spell. The copy targets Ivy. (A copy of an Aura spell becomes a token.)",
    )],
    ..oracle::IVY_GLEEFUL_SPELLTHIEF
};
