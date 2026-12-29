use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// Morph {2} (CR 702.37); the face-up land taps for {C} (CR 605.1a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}")), "Morph {2}")],
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")],
    ..oracle::ZOETIC_CAVERN
};
