use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "You control target player during that player's next turn. Exile Worst Fears." A target that is no longer legal stops
/// the whole spell from resolving, its exile with it (CR 608.2b).
fn control_then_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.control_next(item, player, ControlWindow::Turn { then_extra_turn: false });
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], control_then_exile),
    ..oracle::WORST_FEARS
};
