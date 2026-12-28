use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, strive, targets};
use cantrip_oracle as oracle;

/// "Choose a creature on the battlefield. Any number of target creatures you control each become a copy of that creature until end of
/// turn." (CR 608.2d, 707.2, 611.2c): the creature is chosen as the spell resolves and is not a target, so it may be anyone's, one with
/// hexproof, or a target itself. Its copiable values are read once, before any target changes, and each creature still a legal target
/// becomes them.
fn become_the_chosen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let chosen = choose::select(g, item.controller, item.object, Purpose::CopyWhich, creatures, select::cards(select::exactly(1)))?;
    let Some(&chosen) = chosen.first() else { return Ok(()) };
    let values = g.copiable_values(chosen);
    let becoming = targets::legal_objects(g, item);
    copy::become_copies(g, item.object, &becoming, values, values, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {1}{U} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{1}{U}"))],
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)], become_the_chosen),
    ..oracle::POLYMORPHOUS_RUSH
};
