use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An artifact or another creature" (CR 109.2, 701.21a): "another" is only the creature's, so this creature may be sacrificed
/// while it is an artifact.
fn an_artifact_or_another_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Artifact) || (chars.is(CardType::Creature) && id != asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(sacrifice(1, an_artifact_or_another_creature)),
        effects::plus_one_counter_on_this,
        "{2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::MALEVOLENT_NOBLE
};
