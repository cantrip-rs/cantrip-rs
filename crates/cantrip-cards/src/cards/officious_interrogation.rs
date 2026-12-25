use cantrip_api::*;
use cantrip_mechanics::{effects, strive, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose any number of target players. Investigate X times, where X is the total number of creatures those players control" (CR 115.1,
/// 701.16a, 608.2b): X is counted as the spell resolves, over the chosen players that are still legal targets, and Interrogation's controller
/// investigates that many times (a Clue each, one at a time). With every target gone it does nothing (CR 608.2b); with none chosen X is 0.
fn investigate_for_creatures_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = effects::creatures_target_players_control(g, item);
    for _ in 0..x {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)], investigate_for_creatures_they_control),
    // "This spell costs {W}{U} more to cast for each target beyond the first." (CR 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{W}{U}"))],
    ..oracle::OFFICIOUS_INTERROGATION
};
