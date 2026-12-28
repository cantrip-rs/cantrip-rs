use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Strafe deals 3 damage to target nonred creature." (CR 120.3): the target is a creature that is not red as the layers give it
/// now, read through the card's own colour word (CR 612.2), and it is checked again as the spell resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONRED_CREATURE], effects::damage_first_target::<3>),
    ..oracle::STRAFE
};
