use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "X target creatures can't block this turn." (CR 509.1b, 611.2a, 608.2b): each target still legal as the spell resolves can't block
/// until end of turn, as one instruction; the number of targets is X (CR 107.3a, 115.1).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], effects::each_target_cant_block_this_turn),
    ..oracle::WAVE_OF_INDIFFERENCE
};
