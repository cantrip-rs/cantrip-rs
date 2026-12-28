use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player mills two cards" (CR 701.17a): the player dealt the damage.
fn that_player_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT, that_player_mills_two,
        "Whenever this creature deals combat damage to a player, that player mills two cards.")],
    ..oracle::SHRIEKGEIST
};
