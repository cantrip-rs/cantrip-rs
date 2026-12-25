use cantrip_api::*;
use cantrip_mechanics::{copy, effects, kicker, triggers};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("CopySpell", "remove two +1/+1 counters to copy that spell?", "You may choose new targets for the copy", "Copy it", "Don't copy").no_default();

/// "Whenever you cast a kicked spell" (CR 702.33d), about that spell.
fn you_cast_a_kicked_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_a_spell_about_it(q, me, event)?;
    matches!(*event, Event::SpellCast { spell, .. } if kicker::spell_was_kicked(q, spell)).then_some(fired)
}

/// "You may remove two +1/+1 counters from Verazol. If you do, copy that spell. You may choose new targets for the copy." (CR 122.1,
/// 608.2d, 707.10): exactly two, once; with fewer on it, or Verazol gone, nothing can be removed and nothing is asked (the rulings).
fn remove_two_counters_to_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verazol = item.object;
    let two = is_live(&*g, verazol) && g.obj(verazol).counters(CounterKind::PlusOne) >= 2;
    if two && effects::ask_may(g, item.controller, verazol, Purpose::Ask(&ASK))? && g.remove_counters(verazol, CounterKind::PlusOne, 2) == 2 {
        copy::copy_the_cast_spell(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counter_per_mana_spent),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_kicked_spell),
        remove_two_counters_to_copy,
        "Whenever you cast a kicked spell, you may remove two +1/+1 counters from Verazol. If you do, copy that spell. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)",
    )],
    ..oracle::VERAZOL_THE_SPLIT_CURRENT
};
