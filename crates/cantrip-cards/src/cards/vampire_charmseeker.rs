use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "target instant, sorcery, or creature card from a graveyard" (CR 115.1, 404.1): a card in any graveyard of one of those types.
fn instant_sorcery_or_creature_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Instant, CardType::Sorcery, CardType::Creature])
}

/// "When this creature enters, return target ... card from a graveyard to its owner's hand" (CR 603.1, 400.7): the card goes to its
/// owner's hand as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target instant, sorcery, or creature card from a graveyard to its owner's hand.",
    )
    .targets(&[target(instant_sorcery_or_creature_card_in_a_graveyard)])],
    ..oracle::VAMPIRE_CHARMSEEKER
};
