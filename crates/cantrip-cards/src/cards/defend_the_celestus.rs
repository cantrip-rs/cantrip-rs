use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Distribute three +1/+1 counters among one, two, or three target creatures you control." The targets and their shares are fixed
/// as the spell is cast, each target getting at least one (CR 601.2d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(1, 3)], effects::distribute_plus_one_counters),
    divide: Some(Divide { total: 3, reads: None }),
    ..oracle::DEFEND_THE_CELESTUS
};
