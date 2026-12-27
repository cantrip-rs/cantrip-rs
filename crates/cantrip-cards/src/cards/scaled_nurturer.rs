use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When you spend this mana to cast a Dragon creature spell" (CR 603.7a, 106.3): a delayed ability the mana ability
/// creates, riding the mana it produced (`Adds::when_spent`), so it triggers once for each mana of it spent - wherever the
/// Nurturer has gone by then - and the core counts which mana was. The spell is a creature as it is on the stack (a
/// kindred instant that is a Dragon is none), and "Dragon" is read through the Nurturer's text (CR 612.1: Artificial
/// Evolution changes the word).
fn spent_on_a_dragon_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. }
            if q.chars(spell).is(CardType::Creature)
                && q.chars(spell).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::G).when_spent(0),
        "{T}: Add {G}. When you spend this mana to cast a Dragon creature spell, you gain 2 life.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, spent_on_a_dragon_creature),
        effects::gain_life_amount::<2>,
        "When you spend this mana to cast a Dragon creature spell, you gain 2 life.",
    )],
    ..oracle::SCALED_NURTURER
};
