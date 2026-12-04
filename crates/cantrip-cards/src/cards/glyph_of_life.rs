use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Whenever that creature is dealt damage by an attacking creature this turn" (CR 603.2): the watched Wall dealt damage by a
/// creature that is attacking, or was as it dealt it, and is no spell. The Wall is the subject, and what several attackers
/// deal it at once is one event for the total (`when_dealt_damage`: CR 120.2, 603.2c).
fn by_an_attacking_creature_to_that_creature(q: &dyn Query, asker: &Asker, dealt: &DamageDealt) -> bool {
    let source = dealt.source;
    dealt.target == Target::Object(asker.source)
        && !q.state().obj(source).zone.is(ZoneKind::Stack)
        && (q.is_attacking(source) || q.was_attacking(source))
        && q.chars(source).is(CardType::Creature)
}

/// Set up the delayed ability for the chosen Wall (CR 603.7b).
fn choose_target_wall_creature_whenever(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(wall) = targets::object(g, item, 0) {
        delayed::this_turn(g, item, wall);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::WALL_CREATURE],
        choose_target_wall_creature_whenever,
    ),
    delayed: &[
        triggered(
            when_dealt_damage(by_an_attacking_creature_to_that_creature),
            effects::gain_matched_damage_life,
            "Whenever that creature is dealt damage by an attacking creature this turn, you gain that much life.",
        )
        .damage_amount(),
    ],
    ..oracle::GLYPH_OF_LIFE
};
