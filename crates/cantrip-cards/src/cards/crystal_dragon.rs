use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target artifact, enchantment, or legendary card in your graveyard" (CR 115.1, 404.1, 205.4a): a card there is the types and
/// supertypes it has in a graveyard. No shared target prints the three together, so it is this card's alone.
fn artifact_enchantment_or_legendary_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let chars = q.chars(id);
    q.obj(id).zone == Zone::graveyard(asker.controller)
        && (chars.is(CardType::Artifact) || chars.is(CardType::Enchantment) || chars.supertypes.legendary)
}

/// The Adventure, Rob the Hoard: "Return target artifact, enchantment, or legendary card from your graveyard to your hand."
pub static ROB_THE_HOARD: CardDef = CardDef {
    spell: spell(&[target(artifact_enchantment_or_legendary_card_in_your_graveyard)], effects::return_first_target_to_hand),
    ..oracle::ROB_THE_HOARD
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&ROB_THE_HOARD),
    ..oracle::CRYSTAL_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&ROB_THE_HOARD];
