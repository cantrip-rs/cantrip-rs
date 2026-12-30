use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with a bounty counter on it" (CR 122.1): a creature on the battlefield with a bounty counter when
/// the ability is put on the stack and as it resolves (CR 608.2b).
fn creature_with_a_bounty_counter(q: &dyn Query, _asker: &Asker, t: Target) -> bool {
    targets::is_a_creature(q, t) && matches!(t, Target::Object(id) if q.obj(id).counters(CounterKind::Bounty) > 0)
}

/// "Put a bounty counter on target nonblack creature" (CR 122.1): none if the creature has left the battlefield (CR 400.7).
fn put_a_bounty_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Bounty, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, put_a_bounty_counter, "{T}: Put a bounty counter on target nonblack creature.")
            .targets(&[targets::NONBLACK_CREATURE]),
        ability(TAP, effects::destroy_first_target, "{T}: Destroy target creature with a bounty counter on it.")
            .targets(&[target(creature_with_a_bounty_counter)]),
    ],
    ..oracle::BOUNTY_HUNTER
};
