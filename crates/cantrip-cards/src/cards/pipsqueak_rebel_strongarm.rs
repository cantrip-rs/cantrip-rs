use cantrip_api::*;
use cantrip_oracle as oracle;

/// Pipsqueak, while he has no +1/+1 counter on him (CR 122.1).
fn this_creature_without_a_plus_one_counter(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id == asker.source && q.obj(id).counters(CounterKind::PlusOne) == 0
}

/// "Pipsqueak can't attack alone unless he has a +1/+1 counter on him" (CR 508.1c): a restriction on the whole declaration. While
/// he has no +1/+1 counter, a declaration that attacks with him must have at least one other attacker too; once he has one, no
/// restriction applies, and losing it again brings the restriction back.
pub static CARD: CardDef = CardDef {
    combat_groups: &[CombatGroupRule {
        role: CombatRole::Attacker,
        about: Some(this_creature_without_a_plus_one_counter),
        at_least: 2,
        at_most: u32::MAX,
    }],
    ..oracle::PIPSQUEAK_REBEL_STRONGARM
};
