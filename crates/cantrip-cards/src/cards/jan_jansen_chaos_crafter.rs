use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Sacrifice an artifact creature" (CR 701.21a): an artifact that is also a creature.
fn is_artifact_creature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature)
}

/// "Sacrifice a noncreature artifact" (CR 701.21a): an artifact that is not also a creature.
fn is_noncreature_artifact(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Artifact) && !q.chars(id).is(CardType::Creature)
}

/// "Create two 1/1 colorless Construct artifact creature tokens." (CR 111.4).
fn create_two_constructs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CONSTRUCT_1_1, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(sacrifice(1, is_artifact_creature)),
            tokens::create_two_treasures,
            "{T}, Sacrifice an artifact creature: Create two Treasure tokens.",
        ),
        ability(
            TAP.and(sacrifice(1, is_noncreature_artifact)),
            create_two_constructs,
            "{T}, Sacrifice a noncreature artifact: Create two 1/1 colorless Construct artifact creature tokens.",
        ),
    ],
    ..oracle::JAN_JANSEN_CHAOS_CRAFTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::CONSTRUCT_1_1];
