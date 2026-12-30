use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return up to two target creature cards from your graveyard to your hand" (CR 115.1, 608.2b): the same spell Dutiful Return
/// prints, with the same target filter; an illegal target is skipped and the rest return.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)], effects::return_each_target_to_hand),
    ..oracle::UNMAKE_THE_GRAVES
};
