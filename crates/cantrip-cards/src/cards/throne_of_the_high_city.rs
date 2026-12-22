use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}, {T}, Sacrifice this land: You become the monarch." The sacrifice is part of the cost, so the land is gone before the
/// ability resolves; the controller becomes the monarch as it resolves (CR 726.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}, {T}").and(SACRIFICE_THIS),
            effects::become_monarch,
            "{4}, {T}, Sacrifice this land: You become the monarch.",
        ),
    ],
    ..oracle::THRONE_OF_THE_HIGH_CITY
};
