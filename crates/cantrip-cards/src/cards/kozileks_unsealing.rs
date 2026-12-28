use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 4, 5, or 6" (CR 603.2, 202.3): a creature spell its controller casts,
/// judged on the stack (CR 601.2i) with the mana value its mana cost gives it there (CR 202.3).
fn creature_spell_you_cast_with_mana_value_4_to_6(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Creature) && (4..=6).contains(&q.mana_value(*spell)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever you cast a creature spell with mana value 7 or greater" (CR 603.2, 601.2i, 202.3e): judged on the stack, the X chosen
/// for it counting.
fn you_cast_a_creature_spell_with_mana_value_7_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.mana_value(*spell) >= 7 => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, creature_spell_you_cast_with_mana_value_4_to_6),
            tokens::create_eldrazi_spawns::<2>,
            "Whenever you cast a creature spell with mana value 4, 5, or 6, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mana_value_7_or_greater),
            |g, item| effects::draw(g, item, 3),
            "Whenever you cast a creature spell with mana value 7 or greater, draw three cards.",
        ),
    ],
    ..oracle::KOZILEKS_UNSEALING
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
