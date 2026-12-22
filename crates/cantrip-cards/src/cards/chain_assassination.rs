use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, history, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If another creature died this turn, draw a card." (CR 701.8a, 700.4, 121.1): "another" is judged
/// as the spell begins to resolve, before its target is destroyed, so the target itself is not one of the creatures that died
/// this turn; the draw is the spell controller's, whether or not the target was destroyed (indestructible).
fn destroy_then_draw_if_another_creature_died(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another_died = history::creatures_died_this_turn(g, None) > 0;
    effects::destroy_first_target(g, item)?;
    if another_died {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

/// "Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with
/// an Assassin or commander.)" (CR 702.173a).
pub static CARD: CardDef = CardDef {
    ways: &[freerunning::way(mana("{1}{B}"), "Freerunning {1}{B}")],
    spell: spell(&[targets::CREATURE], destroy_then_draw_if_another_creature_died),
    ..oracle::CHAIN_ASSASSINATION
};
