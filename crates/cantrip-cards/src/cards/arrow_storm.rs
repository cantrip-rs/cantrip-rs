use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Arrow Storm deals 4 damage to any target. Raid — If you attacked this turn, instead Arrow Storm deals 5 damage to that permanent
/// or player and the damage can't be prevented." (CR 608.2c, 615.12): only this damage, not all damage this turn.
fn four_or_five_unpreventable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_attacked_with(g, item.controller) == 0 {
        return effects::damage_first_target::<4>(g, item);
    }
    let target = g.state().target(item, 0);
    g.damage_together_unpreventable(&[(item.object, target, 5)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], four_or_five_unpreventable),
    ..oracle::ARROW_STORM
};
