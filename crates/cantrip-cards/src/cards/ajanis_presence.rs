use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

/// "Any number of target creatures each get +1/+1 and gain indestructible until end of turn" (CR 611.2a, 608.2b): every target still
/// legal as the spell resolves, pumped and given indestructible as one instruction.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 1, Keyword::Indestructible)
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {2}{W} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{2}{W}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effect),
    ..oracle::AJANIS_PRESENCE
};
