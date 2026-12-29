use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature that was dealt damage this turn. Draw a card." (CR 701.8a, 121.1, 608.2b): the card is drawn whether
/// or not the creature was destroyed; with its only target illegal the spell does nothing.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN], effects::destroy_first_target_and_draw_a_card),
    ..oracle::MIRRODIN_AVENGED
};
