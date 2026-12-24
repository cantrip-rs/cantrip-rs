use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, draw};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SacrificeToDraw", "sacrifice this creature to draw three cards?", "Chosen as Impaler Shrike's ability resolves", "Sacrifice", "Don't");

/// "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, draw three cards." The choice is made
/// as the ability resolves (CR 608.2d) and is not offered when this creature can't be sacrificed by its controller (CR 701.21a);
/// the draw follows a sacrifice that happened, whatever became of the creature (CR 608.2c).
fn sacrifice_to_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.can_sacrifice(you, item.object) && ask_may(g, you, item.object, Purpose::Ask(&ASK))? && !g.sacrifice(you, &[item.object]).is_empty() {
        g.end_sentence();
        draw(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER, sacrifice_to_draw_three, "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, draw three cards.")],
    ..oracle::IMPALER_SHRIKE
};
