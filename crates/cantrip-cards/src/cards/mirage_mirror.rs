use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target artifact, creature, enchantment, or land" (CR 115.1), this artifact among them.
fn artifact_creature_enchantment_or_land(q: &dyn Query, _: &Asker, t: Target) -> bool {
    const TYPES: [CardType; 4] = [CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land];
    matches!(t, Target::Object(id) if targets::permanent(q, id) && TYPES.iter().any(|&kind| q.chars(id).is(kind)))
}

/// "This artifact becomes a copy of target [...] until end of turn" (CR 707.2, 611.2a): it loses this ability until then.
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied, Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), become_a_copy, "{2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end of turn.")
        .targets(&[target(artifact_creature_enchantment_or_land)])],
    ..oracle::MIRAGE_MIRROR
};
