use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact and target enchantment." (CR 115.1, 701.8): both targets are destroyed together, and either may be illegal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT, targets::ENCHANTMENT], effects::destroy_each_target),
    ..oracle::STOMP_AND_HOWL
};
