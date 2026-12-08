use cantrip_api::*;
use cantrip_mechanics::{combat, greatest_toughness, statics};
use cantrip_oracle as oracle;

/// "This spell costs {X} less to cast, where X is the greatest toughness among creatures you control" (CR 601.2f): the
/// creatures its caster controls as the total cost is determined, a toughness below zero counting as nothing, and only the
/// generic part of the cost reduced (CR 118.7a).
fn less_by_greatest_toughness(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let greatest = greatest_toughness::among_creatures_you_control(q, player);
    // A negative greatest toughness reduces nothing (CR 107.1b).
    CostDelta::less(u32::try_from(greatest).unwrap_or(0))
}

/// "Creatures you control can attack as though they didn't have defender" (CR 702.3b, 609.4): each creature its controller
/// controls, whatever it attacks.
fn your_creatures_attack_despite_defender(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    statics::creature_you_control(q, asker, creature)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_by_greatest_toughness],
    attacks_despite_defender: &[your_creatures_attack_despite_defender],
    damage_by_toughness: &[combat::your_creature_with_toughness_greater_than_power],
    ..oracle::GHALTA_THE_IMMOVABLE
};
