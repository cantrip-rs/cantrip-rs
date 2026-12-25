use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, strive, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Soldier creature token that's tapped and attacking" (CR 111.2, 508.4): its controller chooses what it attacks as
/// it enters, and it was never declared as an attacker.
fn a_soldier_attacks_too(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let soldier = g.card_id(&tokens::SOLDIER);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, soldier, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], delayed::each_target_gains_its_delayed_ability_until_end_of_turn),
    // The granted ability (the card's delayed ability 0).
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        a_soldier_attacks_too,
        "Whenever this creature attacks, create a 1/1 white Soldier creature token that's tapped and attacking.",
    )],
    ..oracle::LAUNCH_THE_FLEET
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
