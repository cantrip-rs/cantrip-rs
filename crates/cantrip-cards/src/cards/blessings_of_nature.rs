use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Distribute four +1/+1 counters among any number of target creatures" (CR 601.2d, 122.1): the shares are announced as the
/// targets are chosen, one target at a time, each target getting at least one; a target illegal as it resolves takes its
/// counters with it (CR 608.2b), the rule `distribute_plus_one_counters` carries out. Miracle {G}.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 4)], effects::distribute_plus_one_counters),
    divide: Some(Divide { total: 4, reads: None }),
    miracle: Some(mana("{G}")),
    ..oracle::BLESSINGS_OF_NATURE
};
