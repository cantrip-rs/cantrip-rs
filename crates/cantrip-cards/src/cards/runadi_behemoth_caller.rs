use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{enters_with_x_counters, replace_how_the_spell_enters, spell_enters};
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 5 or greater" (CR 601.2i, 202.3e): judged as it is on the stack.
fn you_cast_a_creature_spell_with_mana_value_5_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_spell_you_cast(q, me, event).filter(|fired| fired.subject.object().is_some_and(|spell| q.mana_value(spell) >= 5))
}

/// "That creature enters with X additional +1/+1 counters on it, where X is its mana value minus 4." (CR 614.1c, 122.6): the
/// effect made as the ability resolves, about that spell; one that has left the stack never enters this way (CR 400.7).
fn give_the_spell_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let x = g.mana_value(spell).saturating_sub(4);
    replace_how_the_spell_enters(g, item, spell, x);
    Ok(())
}

/// "Creatures you control with three or more +1/+1 counters on them" (CR 613.1f, 122.1).
fn your_creatures_with_three_plus_one_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).counters(CounterKind::PlusOne) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_5_or_greater),
            give_the_spell_counters,
            "Whenever you cast a creature spell with mana value 5 or greater, that creature enters with X additional +1/+1 counters on it, where X is its mana value minus 4.",
        ),
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_three_plus_one_counters,
        statics::have_haste,
        "Creatures you control with three or more +1/+1 counters on them have haste.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        spell_enters,
        enters_with_x_counters,
        "enters with X additional +1/+1 counters",
    )
    .text("That creature enters with X additional +1/+1 counters on it, where X is its mana value minus 4.")],
    ..oracle::RUNADI_BEHEMOTH_CALLER
};
