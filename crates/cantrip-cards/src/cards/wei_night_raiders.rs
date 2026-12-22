use cantrip_api::*;
use cantrip_mechanics::{each_discards_a_card, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, that player discards a card" (CR 701.9, 120.2): the player who was dealt
/// the damage chooses the card.
fn that_player_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        each_discards_a_card(g, &[player], item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        that_player_discards_a_card,
        "Whenever this creature deals damage to an opponent, that player discards a card.",
    )],
    ..oracle::WEI_NIGHT_RAIDERS
};
