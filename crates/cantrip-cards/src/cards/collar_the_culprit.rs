use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with toughness 4 or greater." (CR 701.8, 115.1): the toughness is checked as the spell is cast and
/// again as it resolves (CR 608.2b). A toughness of exactly 4 is enough.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_TOUGHNESS_4_OR_GREATER], effects::destroy_first_target),
    ..oracle::COLLAR_THE_CULPRIT
};
