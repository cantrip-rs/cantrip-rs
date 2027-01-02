use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target instant, sorcery, or artifact card from your graveyard" (CR 115.1, 404.1).
fn instant_sorcery_or_artifact_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery, CardType::Artifact])
}

/// "You may cast [it] without paying its mana cost. If an instant or sorcery spell cast this way would be put into your
/// graveyard, exile it instead." (CR 608.2g, 118.9, 614.1a): as this resolves or not at all (the ruling); an artifact spell is
/// not exiled (the ruling).
fn may_cast_it_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_cast_first_target(g, item, Some(ManaCost::ZERO), false, ExileInstead::InstantOrSorcery)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_cast_it_free,
        "When this creature enters, you may cast target instant, sorcery, or artifact card from your graveyard without paying its mana cost. If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.",
    )
    .targets(&[target(instant_sorcery_or_artifact_card_in_your_graveyard)])],
    ..oracle::SCHOLAR_OF_THE_LOST_TROVE
};
