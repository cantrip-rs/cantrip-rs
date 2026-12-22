use cantrip_api::*;
use cantrip_mechanics::{effects, target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

/// Far: "Return target creature to its owner's hand."
pub static FAR: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand), ..oracle::FAR };

/// Away: "Target player sacrifices a creature of their choice." Away targets only a player (the rulings).
pub static AWAY: CardDef = CardDef { spell: spell(&[targets::PLAYER], target_player_sacrifices_a_creature), ..oracle::AWAY };

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102): the core makes the fused split
/// spell from the halves.
pub static CARD: CardDef = CardDef { split: Some((&FAR, &AWAY)), fuse: true, ..oracle::FAR_AWAY };

pub static EXTRA: &[&CardDef] = &[&FAR, &AWAY];
