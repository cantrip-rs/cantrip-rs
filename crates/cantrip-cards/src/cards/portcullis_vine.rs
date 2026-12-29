use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "A creature with defender" (CR 702.3).
fn creature_with_defender(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Creature) && c.has(Keyword::Defender)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP).and(sacrifice(1, creature_with_defender)),
        |g, item| effects::draw(g, item, 1),
        "{2}, {T}, Sacrifice a creature with defender: Draw a card.",
    )],
    ..oracle::PORTCULLIS_VINE
};
