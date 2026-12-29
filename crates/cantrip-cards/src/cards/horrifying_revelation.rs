use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card, then mills a card." (CR 701.9a, 701.17a, 115.1): one target, the discard first, then the mill; an empty hand
/// does not stop the mill, nor an empty library the discard (the ruling).
fn target_player_discards_a_card_then_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<1>(g, item)?;
    effects::target_player_mills::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_a_card_then_mills_a_card),
    ..oracle::HORRIFYING_REVELATION
};
