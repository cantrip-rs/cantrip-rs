use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 3 or less" (CR 603.2, 601.2i, 202.3): a spell its controller casts (not a copy,
/// CR 707.10) that is a creature as it is on the stack and has mana value 3 or less there (the X chosen for it counts, CR 202.3e).
/// A creature of mana value 3 qualifies; one of mana value 4 does not.
fn you_cast_a_creature_spell_with_mana_value_at_most_3(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.mana_value(*spell) <= 3 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_at_most_3),
        |g, item| tokens::investigate(g, item.controller),
        "Whenever you cast a creature spell with mana value 3 or less, investigate.",
    )],
    ..oracle::BYGONE_BISHOP
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
