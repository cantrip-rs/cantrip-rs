use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Distribute two +1/+1 counters among one or two target creatures." (CR 601.2d, 122.1): one target gets both, or two targets
/// get one each, shares fixed as the spell goes on the stack (`distribute_plus_one_counters`, as Throw a Line does).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], effects::distribute_plus_one_counters),
    divide: Some(Divide { total: 2, reads: None }),
    ..oracle::ELVEN_RITE
};
