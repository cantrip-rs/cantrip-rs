use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

/// "Any number of target creatures each get +2/+2 until end of turn. Untap those creatures." (CR 611.2a, 701.26, 608.2b): the pump, then
/// the untap of the same targets still legal as the spell resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get::<2, 2>(g, item)?;
    effects::untap_targets(g, item)
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{G} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{G}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effect),
    ..oracle::COLOSSAL_HEROICS
};
