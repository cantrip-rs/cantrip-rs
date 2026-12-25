use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, fight, strive, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, any number of target creatures each get +1/+1 and gain '{T}: This creature fights another target creature.'"
/// (CR 611.2a, 611.2c, 613.1f, 608.2b): every target still legal as the spell resolves is pumped and given the ability as one
/// instruction, so each creature's own controller may activate it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::targets_get::<1, 1>(g, item)?;
        delayed::each_target_gains_its_delayed_ability_until_end_of_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {G} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{G}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], effect),
    // The granted ability (the card's delayed ability 0).
    delayed: &[ability(TAP, fight::this_fights_first_target, "{T}: This creature fights another target creature.")
        .targets(&[targets::OTHER_CREATURE])],
    ..oracle::SETESSAN_TACTICS
};
