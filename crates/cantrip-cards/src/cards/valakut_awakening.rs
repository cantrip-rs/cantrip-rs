use cantrip_api::*;
use cantrip_mechanics::effects::bottom_any_number_then_draw_that_many_plus_one;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::VALAKUT_STONEFORGE
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], bottom_any_number_then_draw_that_many_plus_one),
    back: Some(&BACK),
    ..oracle::VALAKUT_AWAKENING
};
