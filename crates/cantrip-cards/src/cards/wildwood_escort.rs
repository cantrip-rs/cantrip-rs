use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature or battle card in your graveyard" (CR 115.1, 205.2a): a creature card or a battle card in your
/// graveyard.
const CREATURE_OR_BATTLE_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(|q, asker, t| {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature, CardType::Battle])
});

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target creature or battle card from your graveyard to your hand.",
    )
    .targets(&[CREATURE_OR_BATTLE_CARD_IN_YOUR_GRAVEYARD])],
    // "If this creature would die, exile it instead" (CR 614.1a, 700.4): a permanent's own replacement effect.
    replacements: &[replacement(ReplacementKind::ZoneChange, replacements::this_would_die, replacements::exile_instead_apply, "exiled instead of dying")],
    ..oracle::WILDWOOD_ESCORT
};
