use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonblack creatures" (CR 115.1, 105.2).
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && {
        let c = q.chars(id);
        c.is(CardType::Creature) && !c.colors.has(q.words(asker.source).color(Color::Black))
    })
}

/// "Destroy up to X target nonblack creatures ... They can't be regenerated" (CR 701.8a, 701.19c, 608.2b): those still legal,
/// together.
fn destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.destroy_all_no_regen(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            cost("{1}{B}").and(SACRIFICE_THIS),
            destroy,
            "{1}{B}, Sacrifice this enchantment: Destroy up to X target nonblack creatures, where X is the number of verse counters on this enchantment. They can't be regenerated.",
        )
        .targets(&[target(nonblack_creature).between(0, TargetSpec::COUNTED)])
        .counted_by(counters::on_this::<{ CounterKind::Verse as usize }>),
    ],
    ..oracle::VILE_REQUIEM
};
