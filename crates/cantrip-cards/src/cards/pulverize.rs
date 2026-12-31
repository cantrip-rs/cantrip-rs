use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "You may sacrifice two Mountains rather than pay this spell's mana cost." (CR 118.9) and "Destroy all artifacts." (CR 701.8a): the
/// two Mountains are sacrificed as the cost, so the spell is cast without paying its mana cost. The land type is a word of this
/// card's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_all_of_type::<{ CardType::Artifact as u8 }>),
    ways: &[way(
        Cost::sacrifice(2, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>),
        ZoneKind::Hand,
        "Sacrifice two Mountains",
    )],
    ..oracle::PULVERIZE
};
