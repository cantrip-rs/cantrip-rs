use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}{C}{C}{C}. Spend this mana only on costs that contain {X}." (CR 605.1a, 106.6, 107.3): a mana ability, its
/// mana spent only on a cost with an {X} in it - any part of that cost, at any X, 0 included (the card's rulings) -
/// `ManaRestriction::XCosts`, which the engine judges for every kind of cost.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_n(Mana::C, 4).only_for(ManaRestriction::XCosts), "{T}: Add {C}{C}{C}{C}. Spend this mana only on costs that contain {X}.")],
    ..oracle::ROSHEEN_MEANDERER
};
