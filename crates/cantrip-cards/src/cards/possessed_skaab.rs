use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Target instant, sorcery, or creature card in your graveyard" (CR 115.1, 205.2a): a card of one of those three types in your
/// graveyard.
const INSTANT_SORCERY_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(|q, asker, t| {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant, CardType::Sorcery, CardType::Creature])
});

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target instant, sorcery, or creature card from your graveyard to your hand.",
    )
    .targets(&[INSTANT_SORCERY_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    // "If this creature would die, exile it instead" (CR 614.1a, 700.4): a permanent's own replacement effect.
    replacements: &[replacement(ReplacementKind::ZoneChange, replacements::this_would_die, replacements::exile_instead_apply, "exiled instead of dying")],
    ..oracle::POSSESSED_SKAAB
};
