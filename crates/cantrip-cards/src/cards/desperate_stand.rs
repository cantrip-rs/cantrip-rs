use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

/// "Any number of target creatures each get +2/+0 and gain first strike and vigilance until end of turn" (CR 611.2a, 608.2b): every
/// target still legal as the spell resolves, pumped and given both keywords as one instruction.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain_keywords(g, item, 2, 0, &[Keyword::FirstStrike, Keyword::Vigilance])
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {R}{W} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{R}{W}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effect),
    ..oracle::DESPERATE_STAND
};
