use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

/// "Defending player mills three cards" (CR 508.5, 701.17a): the player this creature attacks, or the controller of the planeswalker
/// or the protector of the battle it attacks, still so once it has left combat.
fn defending_player_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.defending_player(item.object) {
        g.mill(player, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        defending_player_mills_three,
        "Whenever this creature becomes blocked, defending player mills three cards.",
    )],
    ..oracle::FLINT_GOLEM
};
