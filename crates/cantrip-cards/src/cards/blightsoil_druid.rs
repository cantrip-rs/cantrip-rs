use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP.and(life(1)), add(Mana::G), "{T}, Pay 1 life: Add {G}."),
    ],
    ..oracle::BLIGHTSOIL_DRUID
};
