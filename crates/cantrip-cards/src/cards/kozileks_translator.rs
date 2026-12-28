use cantrip_api::*;
use cantrip_mechanics::devoid;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[mana_ability(life(1), add(Mana::C), "Pay 1 life: Add {C}. Activate only once each turn.").once_each_turn()],
    ..oracle::KOZILEKS_TRANSLATOR
};
