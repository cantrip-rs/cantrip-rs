use cantrip_api::*;
use cantrip_mechanics::{combat, creatures_you_control, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until end of turn for each creature that
/// player controls" (CR 608.2h, 611.2c): the creatures attacking as the ability resolves get it, and each count is of the
/// creatures that player controls then. A creature attacking a planeswalker is not attacking a player, so it gets nothing.
fn each_attacker_you_control_gets_plus_one_for_each_creature_defender_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacks: Vec<(ObjectId, PlayerId)> = g
        .state()
        .attackers
        .iter()
        .filter_map(|a| match a.target {
            Target::Player(p) if g.controller(a.id) == item.controller => Some((a.id, p)),
            _ => None,
        })
        .collect();
    // One instruction for every attacker (CR 608.2c).
    instruction(g, |g| {
        for (creature, defender) in attacks {
            let n = creatures_you_control(&*g, defender) as i32;
            pump(g, item.object, creature, n, 0);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Jurin must be blocked if able" (CR 509.1c): the requirement is on Jurin as an attacker.
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_attacker_you_control_gets_plus_one_for_each_creature_defender_controls,
        "Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until end of turn for each creature that player controls.",
    )],
    ..oracle::JURIN_LEADING_THE_CHARGE
};
