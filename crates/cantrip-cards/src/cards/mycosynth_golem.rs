use cantrip_api::*;
use cantrip_mechanics::affinity;
use cantrip_oracle as oracle;

/// "Artifact creature spells you cast have affinity for artifacts" (CR 702.41a, 604.1): asked as each spell is cast, of its
/// controller's artifact creature spells only. A spell that has affinity for artifacts itself, a second Mycosynth Golem included, has
/// it twice and costs {2} less for each artifact (CR 702.41b).
fn artifact_creature_spells_you_cast_have_affinity_for_artifacts(
    q: &dyn Query,
    source: ObjectId,
    player: PlayerId,
    costed: Costed,
    targets: &[Target],
) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || !q.chars(spell).is(CardType::Artifact) || !q.chars(spell).is(CardType::Creature) {
        return CostDelta::NONE;
    }
    affinity::for_artifacts(q, source, player, costed, targets)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    cost_changes: &[artifact_creature_spells_you_cast_have_affinity_for_artifacts],
    ..oracle::MYCOSYNTH_GOLEM
};
