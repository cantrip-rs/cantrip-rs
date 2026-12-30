use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may cast Dragon spells and artifact spells as though they had flash" (CR 601.3b, 702.8a): its controller's, from
/// whatever zone something lets them cast the card from, the spell judged as the face that would be cast (CR 601.3e). "Dragon"
/// is read through this card's text (CR 612.2). A land is never cast (CR 305.1).
fn dragon_or_artifact_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    let chars = q.chars(spell);
    let dragon = q.words(asker.source).subtype(Subtype::Dragon);
    caster == asker.controller && (chars.has_subtype(dragon) || chars.is(CardType::Artifact))
}

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text.
pub static CARD: CardDef = CardDef { flash_rules: &[dragon_or_artifact_you_cast], ..oracle::RENARI_MERCHANT_OF_MARVELS };
