use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Destroy all Auras." (CR 701.8a): every Aura on the battlefield, whoever controls it, destroyed at once.
    spell: spell(&[], effects::destroy_all_of_subtype::<{ lands::sub(Subtype::Aura) }>),
    ..oracle::SERENE_HEART
};
