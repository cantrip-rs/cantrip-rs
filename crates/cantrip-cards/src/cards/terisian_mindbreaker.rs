use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{half_of_library_rounded_up, unearth};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, defending player mills half their library, rounded up" (CR 701.17a, 107.1a): half of the
/// library as the ability resolves (cards added in response count), rounded up; nothing if there is no defending player.
fn defending_player_mills_half_rounded_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    let half = half_of_library_rounded_up(g, player);
    g.mill(player, half);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            defending_player_mills_half_rounded_up,
            "Whenever this creature attacks, defending player mills half their library, rounded up.",
        ),
        unearth::ability(mana("{1}{U}{U}{U}"), "Unearth {1}{U}{U}{U}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::TERISIAN_MINDBREAKER
};
