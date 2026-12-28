use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "That player gets two rad counters if they don't have any rad counters. Otherwise, proliferate." (CR 122.1i, 701.34a,
/// 608.2h): whether the damaged player (the trigger's subject) has rad counters is read once, as the ability resolves; one who
/// has left the game is read as they were (CR 800.4i), gets no counters, and the proliferate still happens if they had some.
fn rad_counters_or_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if g.state().player(player).rad() == 0 {
        g.give_rad(player, 2);
        return Ok(());
    }
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        rad_counters_or_proliferate,
        "Whenever this creature deals combat damage to a player, that player gets two rad counters if they don't have any rad counters. Otherwise, proliferate.",
    )],
    ..oracle::VEXING_RADGULL
};
