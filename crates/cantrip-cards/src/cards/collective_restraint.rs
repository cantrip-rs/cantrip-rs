use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Creatures can't attack you unless their controller pays {X} for each creature they control that's attacking you, where X
/// is the number of basic land types among lands you control." (CR 508.1d, 508.1h): X is counted as the cost to attack is
/// determined, and the cost is {X} at that X (CR 107.3c), a cost that contains {X}; a creature attacking a planeswalker you control
/// costs nothing.
fn domain_attack_cost(q: &dyn Query, asker: &Asker, _: ObjectId, target: Target) -> Option<ManaCost> {
    (target == Target::Player(asker.controller)).then(|| ManaCost::defined_x(u32::from(domain::count(q, asker.controller))))
}

/// Domain (an ability word, CR 207.2c).
pub static CARD: CardDef = CardDef { attack_costs: &[domain_attack_cost], ..oracle::COLLECTIVE_RESTRAINT };
