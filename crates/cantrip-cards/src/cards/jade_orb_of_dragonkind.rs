use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{replace_how_the_spell_enters, ENTERS_WITH_A_COUNTER};
use cantrip_oracle as oracle;

/// "When you spend this mana to cast a Dragon creature spell" (CR 603.7a, 106.3): a delayed ability riding the mana, so it
/// triggers once for each mana of it spent, wherever the Orb has gone (its rulings). The spell is a creature as it is on the
/// stack, and "Dragon" is read through the Orb's text (CR 612.1).
fn spent_on_a_dragon_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. }
            if q.chars(spell).is(CardType::Creature)
                && q.chars(spell).has_subtype(q.words(me.source).subtype(Subtype::Dragon)) =>
        {
            Fired::about(Target::Object(spell))
        }
        _ => None,
    }
}

/// "It enters with an additional +1/+1 counter on it and gains hexproof until your next turn." (CR 614.1c, 400.7a): both are
/// given to the spell, and go with the permanent it becomes, so it has hexproof as it enters (its ruling).
fn counter_and_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    instruction(g, |g| {
        replace_how_the_spell_enters(g, item, spell, 0);
        g.add_effect(item.object, spell, EffectKind::AddKeywords(Keywords::of(&[Keyword::Hexproof])), Duration::UntilNextTurnOf(item.controller));
    });
    Ok(())
}

const RIDER: &str = "When you spend this mana to cast a Dragon creature spell, it enters with an additional +1/+1 counter on it and gains hexproof until your next turn.";

/// "{T}: Add {G}." (CR 605.1a) and what its mana does when spent on a Dragon creature spell.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::G).when_spent(0),
        "{T}: Add {G}. When you spend this mana to cast a Dragon creature spell, it enters with an additional +1/+1 counter on it and gains hexproof until your next turn.",
    )],
    delayed: &[triggered(when_asked(EventMask::SPELL_CAST, spent_on_a_dragon_creature), counter_and_hexproof, RIDER)],
    granted_replacements: &[ENTERS_WITH_A_COUNTER.text("it enters with an additional +1/+1 counter on it.")],
    ..oracle::JADE_ORB_OF_DRAGONKIND
};
