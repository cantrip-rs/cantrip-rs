use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(
            cost("{2}{W}{U}{U}").and(TAP).and(SACRIFICE_THIS),
            effects::gain_life_then_draw::<2, 2>,
            "{2}{W}{U}{U}, {T}, Sacrifice this land: You gain 2 life and draw two cards.",
        ),
    ],
    ..oracle::GATES_OF_ISTFELL
};
