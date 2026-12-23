use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature or planeswalker spell" (CR 601.2i, 603.2).
fn you_cast_a_creature_or_planeswalker_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    let chars = q.chars(*spell);
    if chars.is(CardType::Creature) || chars.is(CardType::Planeswalker) { triggers::you_cast_a_spell(q, me, event) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<1>("Ward {1}"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_creature_or_planeswalker_spell),
            effects::venture_into_the_dungeon,
            "Whenever you cast a creature or planeswalker spell, venture into the dungeon. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
        triggered(triggers::YOU_COMPLETE_A_DUNGEON, tokens::create_a_wolf, "Whenever you complete a dungeon, create a 2/2 green Wolf creature token."),
    ],
    ..oracle::VARIS_SILVERYMOON_RANGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
