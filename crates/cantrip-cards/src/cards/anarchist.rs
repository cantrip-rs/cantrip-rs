use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target sorcery card from your graveyard" (CR 115.1, 404.1): a sorcery card in your graveyard.
fn sorcery_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Sorcery])
}

/// "When this creature enters, you may return target sorcery card from your graveyard to your hand."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target sorcery card from your graveyard to your hand.",
    )
    .targets(&[target(sorcery_card_in_your_graveyard)])],
    ..oracle::ANARCHIST
};
