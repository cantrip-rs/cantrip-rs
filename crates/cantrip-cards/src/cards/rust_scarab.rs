use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, you may destroy target artifact or enchantment defending player controls." (CR 509.3c,
/// 701.8a): once, however many creatures block it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
            effects::may_destroy_first_target,
            "Whenever this creature becomes blocked, you may destroy target artifact or enchantment defending player controls.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::RUST_SCARAB
};
