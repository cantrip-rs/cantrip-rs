use cantrip_api::*;
use cantrip_mechanics::typecycling;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "Basic landcycling {1}" (CR 702.29e): from the hand, {1} and discarding this card search the
/// library for a basic land card, reveal it and put it into the hand, then shuffle. It is cycling (CR 702.29f).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        typecycling::basic_landcycling(mana("{1}"), "Basic landcycling {1} ({1}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)"),
    ],
    ..oracle::ASH_BARRENS
};
