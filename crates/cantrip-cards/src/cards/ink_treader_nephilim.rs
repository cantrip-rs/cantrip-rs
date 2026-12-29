use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell, if that spell targets only this creature" (CR 603.2, 603.4, 115.1): any
/// player's; the first of the two times the "if" is asked.
fn instant_or_sorcery_aimed_at_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, _, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(spell);
    let kind = chars.is(CardType::Instant) || chars.is(CardType::Sorcery);
    (kind && only == me.source).then_some(Target::Object(spell)).and_then(Fired::about)
}

/// "If that spell targets only this creature, copy the spell for each other creature that spell could target. Each copy targets a
/// different one of those creatures." (CR 603.4, 707.10d): the "if" asked again, of the spell as it is or as it last was on the stack
/// (CR 608.2h), so one whose target was changed is not copied. The creatures are anybody's; this ability's controller controls every
/// copy, whoever cast the spell.
fn copy_for_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let still = item.subject.object().and_then(|spell| targets::spell_targeting_only_one_object(g, spell)).is_some_and(|(_, only)| only == item.object);
    if !still {
        return Ok(());
    }
    copy::copy_for_each_it_could_target(g, item, item.subject, |q, t| {
        matches!(t, Target::Object(id) if id != item.object && targets::permanent(q, id) && q.chars(id).is(CardType::Creature))
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, instant_or_sorcery_aimed_at_only_this),
        copy_for_each_other_creature,
        "Whenever a player casts an instant or sorcery spell, if that spell targets only this creature, copy the spell for each other creature that spell could target. Each copy targets a different one of those creatures.",
    )],
    ..oracle::INK_TREADER_NEPHILIM
};
