use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, threshold};
use cantrip_oracle as oracle;

/// "Lightning Surge deals 4 damage to any target. Threshold - If there are seven or more cards in your graveyard, instead Lightning
/// Surge deals 6 damage to that permanent or player and the damage can't be prevented." The count is taken as it resolves, and the
/// spell itself is not in the graveyard then (CR 608.2h). Nothing is dealt to an illegal target (CR 608.2b).
fn lightning_surge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !threshold(g, item.controller) {
        cantrip_mechanics::damage_target(g, item, 0, 4);
    } else if g.target_legal(item, 0) {
        let target = g.state().target(item, 0);
        g.damage_together_unpreventable(&[(item.object, target, 6)]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], lightning_surge),
    ways: &[flashback::way(cost("{5}{R}{R}"), "Flashback {5}{R}{R}")],
    ..oracle::LIGHTNING_SURGE
};
