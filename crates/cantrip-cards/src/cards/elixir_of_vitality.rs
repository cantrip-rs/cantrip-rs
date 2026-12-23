use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::gain_life_amount::<4>, "{T}, Sacrifice this artifact: You gain 4 life."),
        ability(cost("{8}").and(TAP).and(SACRIFICE_THIS), effects::gain_life_amount::<8>, "{8}, {T}, Sacrifice this artifact: You gain 8 life."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::ELIXIR_OF_VITALITY
};
