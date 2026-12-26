use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "If an artifact would deal damage to you" (CR 615.1, 109.5): the type of the source as it would deal the damage.
fn an_artifact_would_damage_you(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Player(asker.controller) && q.damage_source_chars(d.source).is(CardType::Artifact)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents 1 of the damage",
        applies: an_artifact_would_damage_you,
        amount: PreventionAmount::Specific(prevention::prevent_this_many::<1>),
        then: None,
    }],
    ..oracle::SPHERE_OF_PURITY
};
