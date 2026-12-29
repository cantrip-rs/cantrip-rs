use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature that was dealt damage this turn. Draw a card." (CR 701.8a, 120.2): the target is the
/// shared damaged-creature filter (Fatal Blow's too), judged as it is chosen and again as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN], effects::destroy_first_target_and_draw_a_card),
    ..oracle::YOU_ARE_ALREADY_DEAD
};
