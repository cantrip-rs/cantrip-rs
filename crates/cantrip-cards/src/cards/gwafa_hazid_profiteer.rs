use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a bribery counter on target creature you don't control. Its controller draws a card." (CR 122.1, 121.1)
fn bribe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Bribery, 1);
    g.end_sentence();
    let controller = g.controller(creature);
    g.draw(controller, 1);
    Ok(())
}

fn is_bribed(q: &dyn Query, creature: ObjectId) -> bool {
    q.obj(creature).counters(CounterKind::Bribery) > 0
}

/// "Creatures with bribery counters on them can't attack" (CR 508.1c): whoever controls them, and whatever they would attack.
fn they_cant_attack(q: &dyn Query, _: &Asker, creature: ObjectId, _: Target) -> bool {
    !is_bribed(q, creature)
}

/// "... or block" (CR 509.1b).
fn they_cant_block(q: &dyn Query, _: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !is_bribed(q, blocker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{U}").and(TAP),
        bribe,
        "{W}{U}, {T}: Put a bribery counter on target creature you don't control. Its controller draws a card.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    attack_rules: &[they_cant_attack],
    block_rules: &[they_cant_block],
    ..oracle::GWAFA_HAZID_PROFITEER
};
