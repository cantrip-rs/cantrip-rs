use cantrip_api::*;
use cantrip_mechanics::{next_creature_counter, triggers};
use cantrip_oracle as oracle;

/// The creature types noted for this Saga so far: each note is a choice made for its chapter ability, told to every player
/// (CR 101.4b), so it is in the history under the Saga. One that left the battlefield and returned is a new object with none noted
/// (CR 400.7).
fn noted(q: &dyn Query, saga: ObjectId) -> Vec<Subtype> {
    q.history()
        .select(EventQuery::kind(EventMask::CHOSE).object(saga))
        .filter_map(|record| {
            let Event::Chose { source, choice: ChoiceMade::Subtype(subtype), .. } = record.event else { return None };
            (source == saga).then_some(subtype)
        })
        .collect()
}

/// "Note a creature type that hasn't been noted for this Saga. When you next cast a creature spell of that type this turn, that
/// creature enters with an additional +1/+1 counter on it." (CR 205.3m, 608.2d, 603.7b): the type is chosen as the chapter
/// resolves, from those not yet noted, and is carried by the delayed ability, which the chapter sets up whatever becomes of the
/// Saga.
fn note_a_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let already = noted(g, item.object);
    let choices: Vec<Subtype> = Subtype::CREATURE_TYPES.iter().copied().filter(|t| !already.contains(t)).collect();
    let mut chosen = None;
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        let ask = RequestKind::ChooseSubtype { source: item.object, choices: choices.clone(), purpose: WordUse::Chosen };
        // The core holds the answer to the question: one of the types offered.
        if let Answer::Subtype(subtype) = g.ask(you, ask)? {
            chosen = Some(subtype);
        }
        Ok(())
    })?;
    if let Some(subtype) = chosen {
        let delayed = AbilityRef::delayed(item.ability.card, 0);
        g.delayed_trigger_carrying(DelayedWhen::NextThisTurn, item.object, you, delayed, Target::None, ChosenValue::Subtype(subtype));
    }
    Ok(())
}

/// "When you next cast a creature spell of that type this turn" (CR 603.7b): a creature spell you cast that has the noted type as
/// it stands on the stack.
fn creature_spell_of_the_noted_type(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, me, event)?;
    let subtype = q.delayed_chosen()?.subtype()?;
    matches!(fired.subject, Target::Object(spell) if q.chars(spell).has_subtype(subtype)).then_some(fired)
}

const TEXT: &str = "I, II, III, IV, V, VI \u{2014} Note a creature type that hasn't been noted for this Saga. When you next cast a creature spell of that type this turn, that creature enters with an additional +1/+1 counter on it.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, note_a_type, TEXT),
        chapter(2, note_a_type, TEXT),
        chapter(3, note_a_type, TEXT),
        chapter(4, note_a_type, TEXT),
        chapter(5, note_a_type, TEXT),
        chapter(6, note_a_type, TEXT),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, creature_spell_of_the_noted_type),
        next_creature_counter::give_the_spell_a_counter,
        "When you next cast a creature spell of that type this turn, that creature enters with an additional +1/+1 counter on it.",
    )],
    granted_replacements: &[next_creature_counter::ENTERS_WITH_A_COUNTER.text("that creature enters with an additional +1/+1 counter on it.")],
    ..oracle::LONG_LIST_OF_THE_ENTS
};
