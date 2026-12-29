use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever another nontoken Ooze creature you control dies" (CR 700.4, 603.10a): a creature with the type Ooze, the word read through
/// this creature's text (CR 612), as it last was on the battlefield. The ability is about that creature.
fn another_nontoken_ooze_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_nontoken_creature_dies(q, me, event)?;
    let died = fired.subject.object()?;
    (q.controller(died) == me.controller && q.chars(died).has_subtype(q.words(me.source).subtype(Subtype::Ooze))).then_some(fired)
}

/// "Create two tokens that are copies of that creature, except they're 2/2 and they aren't legendary" (CR 707.2, 707.9b, 608.2h): of the
/// creature as it last was on the battlefield, both at once.
fn two_smaller_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let values = g.copiable_values(creature).sized(2, 2).nonlegendary();
    g.create_token_copies_of(values, item.controller, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_ooze_creature_you_control_dies),
        two_smaller_copies,
        "Whenever another nontoken Ooze creature you control dies, create two tokens that are copies of that creature, except they're 2/2 and they aren't legendary.",
    )],
    ..oracle::UUGGUU_THE_OMNIPLASM
};
