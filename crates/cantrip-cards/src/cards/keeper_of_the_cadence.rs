use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target artifact, instant, or sorcery card from a graveyard" (CR 115.1): in any player's graveyard, and of any one of
/// the three card types.
fn artifact_instant_or_sorcery_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact, CardType::Instant, CardType::Sorcery])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), library::put_first_target_on_the_bottom, "{3}: Put target artifact, instant, or sorcery card from a graveyard on the bottom of its owner's library.")
            .targets(&[target(artifact_instant_or_sorcery_card_in_a_graveyard)]),
    ],
    ..oracle::KEEPER_OF_THE_CADENCE
};
