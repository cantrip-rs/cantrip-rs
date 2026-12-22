use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

/// "An artifact, creature, or land", for the cost (CR 118.3, 701.21a).
fn artifact_creature_or_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{R}"), "Suspend 10\u{2014}{R}"),
        ability(
            sacrifice(1, artifact_creature_or_land),
            effects::remove_a_counter_from_this::<{ CounterKind::Time as usize }>,
            "Sacrifice an artifact, creature, or land: Remove a time counter from this card. Activate only if this card is suspended.",
        )
        .from(ZoneKind::Exile)
        .condition(suspend::suspended),
    ],
    suspend: Some(SuspendDef { count: 10, cost: mana("{R}") }),
    ..oracle::GREATER_GARGADON
};
