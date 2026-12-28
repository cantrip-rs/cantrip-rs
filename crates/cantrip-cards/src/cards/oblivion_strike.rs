use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature." (CR 701.13a, 115.1): the spell's one target is a creature, any controller's (CR 601.2c); nothing is exiled
/// if it is no longer a legal target as this resolves (CR 608.2b). Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE], effects::exile_targets),
    ..oracle::OBLIVION_STRIKE
};
