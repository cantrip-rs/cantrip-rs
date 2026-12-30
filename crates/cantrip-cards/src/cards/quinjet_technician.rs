use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        mana_ability(TAP, add_n(Mana::R, 2).only_for(ManaRestriction::PowerUpAbilities), "{T}: Add {R}{R}. Spend this mana only to activate power-up abilities."),
    ],
    ..oracle::QUINJET_TECHNICIAN
};
