use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land and all other lands with the same name as that land." (CR 115.1, 701.8a): the other lands destroyed are the
/// lands of that name on the battlefield when this resolves, whoever controls them.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effects::destroy_first_target_and_all_others_with_its_name::<{ CardType::Land as u8 }>),
    ..oracle::WAKE_OF_DESTRUCTION
};
