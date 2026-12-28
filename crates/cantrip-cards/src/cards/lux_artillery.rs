use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an artifact creature spell" (CR 603.2, 601.2i), about the spell.
fn artifact_creature_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Artifact) && q.chars(*spell).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "It gains sunburst" (CR 702.44a, 613.1f): the spell has it, and so does the permanent it becomes (CR 400.7a), which enters
/// with a counter for each color of mana already spent on it. Each sunburst it has applies separately (CR 702.44d).
fn it_gains_sunburst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    g.add_effect(item.object, spell, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

/// "If there are thirty or more counters among artifacts and creatures you control" (CR 603.4, 122.1): counters of every kind.
fn thirty_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature))
        .map(|id| i64::from(q.obj(id).counters_in_all()))
        .sum::<i64>()
        >= 30
}

pub static CARD: CardDef = CardDef {
    delayed: &[sunburst::GIVEN],
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, artifact_creature_spell_you_cast),
            it_gains_sunburst,
            "Whenever you cast an artifact creature spell, it gains sunburst.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            effects::damage_each_opponent_n::<10>,
            "At the beginning of your end step, if there are thirty or more counters among artifacts and creatures you control, this artifact deals 10 damage to each opponent.",
        )
        .condition(thirty_counters),
    ],
    ..oracle::LUX_ARTILLERY
};
