use cantrip_api::*;
use cantrip_mechanics::{select, targets};
use cantrip_oracle as oracle;

/// "Return those creatures to their owners' hands": each one that is still a legal target (CR 608.2b), so when one of the two has become
/// illegal the other is still returned if it is still legal.
fn return_both(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[TargetSpec { min: 2, max: 2, ..targets::CREATURE }.together(select::CONTROLLED_BY_DIFFERENT_PLAYERS)], return_both),
    ..oracle::RUN_AWAY_TOGETHER
};
