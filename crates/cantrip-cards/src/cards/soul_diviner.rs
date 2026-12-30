use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An artifact, creature, land, or planeswalker you control" (CR 122.1, 602.2b): a permanent of any of those four types, the counter
/// removed from which is chosen as the cost is paid. An enchantment is not one of them.
fn artifact_creature_land_or_planeswalker(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Land) || chars.is(CardType::Planeswalker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(remove_counters_among(1, artifact_creature_land_or_planeswalker)),
        |g, item| effects::draw(g, item, 1),
        "{T}, Remove a counter from an artifact, creature, land, or planeswalker you control: Draw a card.",
    )],
    ..oracle::SOUL_DIVINER
};
