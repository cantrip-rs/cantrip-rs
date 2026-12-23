use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Bast can't attack unless you control three or more creatures" (CR 508.1c): counted as the declaration is made, Bast among
/// them. Only Bast is restricted; another attacker is asked and allowed.
fn attack_rule(q: &dyn Query, asker: &Asker, attacker: ObjectId, _defender: Target) -> bool {
    attacker != asker.source || triggers::you_control_three_or_more_creatures(q, asker)
}

/// "Bast can't block unless you control three or more creatures" (CR 509.1b): the same count, read as blockers are declared.
fn block_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    blocker != source || creatures_you_control(q, q.controller(source)) >= 3
}

/// "Whenever you attack, target attacking creature gets +X/+X until end of turn, where X is the number of creatures you control"
/// (CR 608.2h): X is counted once, as the ability resolves. The target may be any attacking creature, not only one you control.
fn target_gets_plus_x_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = creatures_you_control(g, item.controller) as i32;
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        target_gets_plus_x_plus_x,
        "Whenever you attack, target attacking creature gets +X/+X until end of turn, where X is the number of creatures you control.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    attack_rules: &[attack_rule],
    block_rules: &[block_rule],
    ..oracle::BAST_PANTHER_GODDESS
};
