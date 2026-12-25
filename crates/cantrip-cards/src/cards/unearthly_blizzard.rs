use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to three target creatures can't block this turn." (CR 509.1a, 611.2a, 115.1): each target still legal as the spell
/// resolves can't block until end of turn, as one instruction; zero targets is allowed (CR 601.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], effects::each_target_cant_block_this_turn),
    ..oracle::UNEARTHLY_BLIZZARD
};
