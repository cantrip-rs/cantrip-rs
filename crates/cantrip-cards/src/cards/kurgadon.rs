use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 6 or greater" (CR 603.2, 202.3): judged on the spell as it is cast (CR 601.2i),
/// the X chosen for it counted (CR 202.3e).
fn you_cast_a_creature_spell_with_mana_value_six_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_with_mana_value_at_least::<6>(q, me, event)
        .filter(|_| matches!(event, Event::SpellCast { spell, .. } if q.chars(*spell).is(CardType::Creature)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_six_or_greater),
        effects::three_plus_one_counters_on_this,
        "Whenever you cast a creature spell with mana value 6 or greater, put three +1/+1 counters on this creature.",
    )],
    ..oracle::KURGADON
};
