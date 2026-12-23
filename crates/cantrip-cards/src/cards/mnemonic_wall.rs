use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return target instant or sorcery card from your graveyard to your hand" (CR 115.1, 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_return_first_target_to_hand,
        "When this creature enters, you may return target instant or sorcery card from your graveyard to your hand.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::MNEMONIC_WALL
};
