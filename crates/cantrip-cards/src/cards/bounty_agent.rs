use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target legendary permanent that's an artifact, creature, or enchantment" (CR 115.1, 205.4a), whoever controls it.
fn legendary_artifact_creature_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let one_of_them = |id| {
        let chars = q.chars(id);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment)
    };
    (targets::LEGENDARY_PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if one_of_them(id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{T}, Sacrifice this creature: Destroy target legendary permanent that's an artifact, creature, or enchantment.",
    )
    .targets(&[target(legendary_artifact_creature_or_enchantment)])],
    ..oracle::BOUNTY_AGENT
};
