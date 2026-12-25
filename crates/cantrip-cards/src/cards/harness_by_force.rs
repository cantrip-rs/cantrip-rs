use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets};
use cantrip_oracle as oracle;

/// "Gain control of any number of target creatures until end of turn. Untap those creatures. They gain haste until end of turn." (CR
/// 608.2b, 613.1b, 611.2a, 702.10): every creature still a legal target, whoever controls it and tapped or not.
fn harness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::gain_control_untap_and_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {2}{R} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{2}{R}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], harness),
    ..oracle::HARNESS_BY_FORCE
};
