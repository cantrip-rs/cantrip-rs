use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{W} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{W}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], |g, item| effects::targets_gain(g, item, Keyword::DoubleStrike)),
    ..oracle::PHALANX_FORMATION
};
