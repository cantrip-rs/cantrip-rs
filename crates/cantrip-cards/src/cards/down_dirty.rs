use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards." (CR 701.9): their choice, the player being the first target.
pub static DOWN: CardDef = CardDef { spell: spell(&[targets::PLAYER], effects::target_player_discards::<2>), ..oracle::DOWN };

/// "Return target card from your graveyard to your hand." (CR 400.7): the card is a graveyard object chosen as the spell is cast.
pub static DIRTY: CardDef = CardDef { spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand), ..oracle::DIRTY };

pub static CARD: CardDef = CardDef { split: Some((&DOWN, &DIRTY)), fuse: true, ..oracle::DOWN_DIRTY };
pub static EXTRA: &[&CardDef] = &[&DOWN, &DIRTY];
