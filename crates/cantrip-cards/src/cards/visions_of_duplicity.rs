use cantrip_api::*;
use cantrip_mechanics::{commander, exchange, flashback, targets::CREATURE_YOU_DONT_CONTROL};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in
/// the command zone" (CR 601.2f, 118.7, 903.3): whoever controls it there; 0 without one, and a commander anywhere else counts for
/// nothing.
fn less_by_your_greatest_commander(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let there = |&id: &ObjectId| matches!(q.obj(id).zone.kind(), ZoneKind::Battlefield | ZoneKind::Command);
    CostDelta::less(commander::owned_by(q.state(), player).filter(there).map(|id| q.mana_value(id)).max().unwrap_or(0))
}

/// "Exchange control of two target creatures you don't control" (CR 701.12a-b): an exchange between two other players.
pub static CARD: CardDef = CardDef {
    spell: spell(&[CREATURE_YOU_DONT_CONTROL.between(2, 2)], exchange::control_of_two_targets),
    ways: &[flashback::way(cost("{8}{U}{U}"), "Flashback {8}{U}{U}").cost_change(less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_DUPLICITY
};
