use cantrip_api::*;
use cantrip_mechanics::{graveyards, triggers};
use cantrip_oracle as oracle;

/// "All artifact and enchantment cards from all graveyards" (CR 205.2a, 404.1): every card in any graveyard that is either.
fn artifact_and_enchantment_cards_in_graveyards(g: &dyn Game) -> Vec<ObjectId> {
    let either = |&id: &ObjectId| [CardType::Artifact, CardType::Enchantment].iter().any(|&kind| g.chars(id).is(kind));
    graveyards::cards_in_graveyards(g.state()).filter(either).collect()
}

/// "Exile all artifact and enchantment cards from all graveyards" (CR 406.2), together.
fn exile_artifacts_and_enchantments_in_graveyards(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let cards = artifact_and_enchantment_cards_in_graveyards(g);
    g.exile_all(&cards);
    Ok(())
}

/// "Return all artifact and enchantment cards from all graveyards to their owners' hands" (CR 400.7), together. The cards this
/// creature exiled as it entered are in no graveyard, so they stay exiled.
fn return_artifacts_and_enchantments_from_graveyards(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let cards = artifact_and_enchantment_cards_in_graveyards(g);
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_artifacts_and_enchantments_in_graveyards,
            "When this creature enters, exile all artifact and enchantment cards from all graveyards.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            return_artifacts_and_enchantments_from_graveyards,
            "When this creature leaves the battlefield, return all artifact and enchantment cards from all graveyards to their owners' hands.",
        ),
    ],
    ..oracle::SAPRAZZAN_BAILIFF
};
