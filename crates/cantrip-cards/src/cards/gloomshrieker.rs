use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target permanent card from your graveyard to your hand.",
    )
    .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    // "If this creature would die, exile it instead" (CR 614.1a, 700.4): a permanent's own replacement effect.
    replacements: &[replacement(ReplacementKind::ZoneChange, replacements::this_would_die, replacements::exile_instead_apply, "exiled instead of dying")],
    ..oracle::GLOOMSHRIEKER
};
