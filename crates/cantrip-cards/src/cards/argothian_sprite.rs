use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by artifact creatures" (CR 509.1b): only a creature blocks, so a blocker that is an artifact is an
/// artifact creature.
fn cant_be_blocked_by_artifact_creatures(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || !q.chars(blocker).is(CardType::Artifact)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}"),
        effects::two_plus_one_counters_on_this,
        "{7}: Put two +1/+1 counters on this creature.",
    )],
    block_rules: &[cant_be_blocked_by_artifact_creatures],
    ..oracle::ARGOTHIAN_SPRITE
};
