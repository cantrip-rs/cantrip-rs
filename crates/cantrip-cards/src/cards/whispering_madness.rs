use cantrip_api::*;
use cantrip_mechanics::{cipher, effects};
use cantrip_oracle as oracle;

/// "Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way. Cipher"
/// (CR 701.9a, 121.1, 702.99a): the discard-and-draw, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_discards_hand_then_draws_the_greatest(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::WHISPERING_MADNESS
};
