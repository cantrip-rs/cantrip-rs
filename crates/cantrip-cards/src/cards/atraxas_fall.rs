use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact, battle, enchantment, or creature with flying" (CR 115.1): a permanent that is one of those kinds, a creature only
/// when it has flying.
fn artifact_battle_enchantment_or_creature_with_flying(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let chars = q.chars(id);
    targets::permanent(q, id)
        && (chars.is(CardType::Artifact)
            || chars.is(CardType::Battle)
            || chars.is(CardType::Enchantment)
            || (chars.is(CardType::Creature) && chars.keywords.has(Keyword::Flying)))
}

/// "Destroy target artifact, battle, enchantment, or creature with flying." (CR 701.8a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_battle_enchantment_or_creature_with_flying)], effects::destroy_first_target),
    ..oracle::ATRAXAS_FALL
};
