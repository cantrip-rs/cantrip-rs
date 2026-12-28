use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards" (CR 701.9a): the opponent chooses the two cards it discards.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_discards::<2>),
    ..oracle::DECEPTION
};
