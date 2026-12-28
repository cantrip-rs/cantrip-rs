use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. Each player mills two cards." (CR 701.17a, 115.1): the bounce, then each player
/// mills from their own library. A spell whose only target is gone does not resolve (CR 608.2b), so no one mills then.
fn return_target_then_each_player_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    effects::each_player_mills::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], return_target_then_each_player_mills_two),
    ..oracle::WINDS_OF_REBUKE
};
