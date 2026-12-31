use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "You may sacrifice a Mountain rather than pay this spell's mana cost." (CR 118.9) and "Destroy target artifact." (CR 701.8a):
/// the Mountain is sacrificed as the cost, so the spell is cast without paying its mana cost. The land type is a word of this
/// card's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    ways: &[way(
        Cost::sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>),
        ZoneKind::Hand,
        "Sacrifice a Mountain",
    )],
    ..oracle::CRASH
};
