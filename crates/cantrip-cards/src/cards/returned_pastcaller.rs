use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Spirit, instant, or sorcery card from your graveyard" (CR 115.1, 205.3): one card in the asker's own graveyard that is a Spirit
/// or an instant or sorcery. Both halves are the existing graveyard filters; a card that is both matches once.
fn spirit_instant_or_sorcery_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery])
        || targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Spirit])
}

/// "When this creature enters, return target Spirit, instant, or sorcery card from your graveyard to your hand." The target is chosen
/// when the trigger goes on the stack; with no such card in your graveyard the trigger has no target and does nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target Spirit, instant, or sorcery card from your graveyard to your hand.",
    )
    .targets(&[target(spirit_instant_or_sorcery_card_in_your_graveyard)])],
    ..oracle::RETURNED_PASTCALLER
};
