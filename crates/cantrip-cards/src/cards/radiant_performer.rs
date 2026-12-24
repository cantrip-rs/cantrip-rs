use cantrip_api::*;
use cantrip_mechanics::{choose, history, triggers};
use cantrip_oracle as oracle;

/// "Target spell or ability that targets only a single permanent or player" (CR 115.1, 115.9): one on the stack whose targets are all the
/// same permanent or the same player, however many times it says "target" (the ruling).
fn targets_only_a_single_permanent_or_player(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let named = |item: &&StackItem| t == if item.kind == StackKind::Spell { Target::Object(item.object) } else { Target::Ability(item.serial) };
    let Some(item) = q.state().stack.iter().find(named) else { return false };
    let mut chosen = q.state().targets(item).iter().filter(|&&target| target != Target::None);
    let Some(&first) = chosen.next() else { return false };
    let permanent_or_player = match first {
        Target::Object(id) => q.obj(id).zone.is(ZoneKind::Battlefield),
        other => matches!(other, Target::Player(_)),
    };
    permanent_or_player && chosen.all(|&target| target == first)
}

/// "Copy that spell or ability for each other permanent or player the spell or ability could target. Each copy targets a different one of
/// those permanents and players" (CR 707.10, 601.2c): you control every copy and choose which of them comes when, so the last one put on
/// the stack resolves first and the original after them all (the ruling).
fn copy_for_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let original = g.state().target(item, 0);
    let mut others = g.other_things_it_could_target(original);
    while let Some(next) = choose::one_target(g, item.controller, item.object, others.clone(), "target of the next copy, the last one resolving first")? {
        others.retain(|&t| t != next);
        g.copy_targeting(original, item.controller, next)?;
    }
    Ok(())
}

/// Flash is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        copy_for_each_other,
        "When this creature enters, if you cast it from your hand, choose target spell or ability that targets only a single permanent or player. Copy that spell or ability for each other permanent or player the spell or ability could target. Each copy targets a different one of those permanents and players.",
    )
    .targets(&[target(targets_only_a_single_permanent_or_player)])
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::RADIANT_PERFORMER
};
