use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{enters_with_x_counters, replace_how_the_spell_enters, spell_enters};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color. When you next cast a creature spell this turn, ..." (CR 605.1a, 603.7a, 603.7b): the mana
/// and the delayed trigger are made as the mana ability resolves, so activating it while casting the creature spell still
/// counts that spell, and it triggers once.
fn add_mana_and_watch(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    let card = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::NextThisTurn, asker.source, asker.controller, AbilityRef::delayed(card, 0), Target::None);
    Ok(())
}

/// "... that creature enters with two additional +1/+1 counters on it." (CR 614.1c, 122.6, 614.12).
fn two_counters_for_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    replace_how_the_spell_enters(g, item, spell, 2);
    Ok(())
}

/// "Whenever another permanent you control is put into a graveyard from the battlefield, if it had one or more counters on it"
/// (CR 603.6c, 603.10a, 603.4): looked back on, so judged as the permanent last was, under the controller it last had, with
/// counters of every kind (its ruling).
fn another_permanent_with_counters_put_into_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if *old != me.source
                && from.is(ZoneKind::Battlefield)
                && to.is(ZoneKind::Graveyard)
                && q.obj(*old).controller == me.controller
                && effects::counters_on(q, *old) > 0 =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "You may put that number of +1/+1 counters on target creature." (CR 608.2h): the number it had as it last was.
fn may_put_that_number(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let Target::Object(gone) = item.subject else { return Ok(()) };
    let n = effects::counters_on(g, gone) as i32;
    // The question's number is a caption only; every counter is put.
    let asked = Purpose::PutCounters(CounterKind::PlusOne, u8::try_from(n).unwrap_or(u8::MAX));
    if effects::ask_may(g, item.controller, item.object, asked)? {
        g.add_counters(creature, CounterKind::PlusOne, n);
    }
    Ok(())
}

const NEXT: &str = "When you next cast a creature spell this turn, that creature enters with two additional +1/+1 counters on it.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_any_color(1).by(add_mana_and_watch),
            "Grand Summon \u{2014} {T}: Add one mana of any color. When you next cast a creature spell this turn, that creature enters with two additional +1/+1 counters on it.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_permanent_with_counters_put_into_a_graveyard),
            may_put_that_number,
            "Whenever another permanent you control is put into a graveyard from the battlefield, if it had one or more counters on it, you may put that number of +1/+1 counters on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    delayed: &[triggered(triggers::CREATURE_SPELL_YOU_CAST, two_counters_for_that_creature, NEXT)],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        spell_enters,
        enters_with_x_counters,
        "enters with two additional +1/+1 counters",
    )
    .text("that creature enters with two additional +1/+1 counters on it.")],
    ..oracle::YUNA_GRAND_SUMMONER
};
