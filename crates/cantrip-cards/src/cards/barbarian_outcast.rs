use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "When you control no Swamps, sacrifice this creature." (CR 603.8): the state trigger, read through the source's words
/// (CR 612.2). Bog Serpent prints the same sentence.
pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(lands::you_control_no_land_type::<{ lands::sub(Subtype::Swamp) }>, effects::sacrifice_self,
        "When you control no Swamps, sacrifice this creature.")],
    ..oracle::BARBARIAN_OUTCAST
};
