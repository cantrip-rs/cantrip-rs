use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player mills three cards. Then you return up to two creature cards from your graveyard to your hand." (CR 701.17a,
/// 101.4, 608.2c, 608.2d): the mill is complete first, so the cards it put there can be chosen, as the spell resolves.
fn unseal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_mills::<3>(g, item)?;
    g.end_sentence();
    effects::return_up_to_two_creature_cards_from_your_graveyard_to_your_hand(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], unseal), ..oracle::UNSEAL_THE_NECROPOLIS };
