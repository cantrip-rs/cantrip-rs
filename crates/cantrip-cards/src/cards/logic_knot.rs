use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}" (CR 118.12a, 107.3): the X announced for this spell, which delve may pay for
/// as it does any generic mana (CR 702.66a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays_x),
    ..oracle::LOGIC_KNOT
};
