use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player mills a card" (CR 701.17a): the opponent dealt the damage.
fn that_player_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 1);
    }
    Ok(())
}

/// "Whenever this creature deals damage to an opponent, that player mills a card." (CR 120.2, 701.17a): any damage, in combat or not,
/// one card however much it is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent), that_player_mills_a_card,
        "Whenever this creature deals damage to an opponent, that player mills a card.")],
    ..oracle::REEF_PIRATES
};
