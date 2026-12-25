use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Pay 2 life: Return Selenia to its owner's hand." (CR 118.3, 602.2): paying life is the cost, so it can't be paid
/// with less life than 2, and the life is paid before the ability goes on the stack (CR 601.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(2), effects::return_this_to_hand, "Pay 2 life: Return Selenia to its owner's hand.")],
    ..oracle::SELENIA_DARK_ANGEL
};
