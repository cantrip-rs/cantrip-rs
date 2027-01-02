use cantrip_api::*;
use cantrip_mechanics::{effects, statics::{have_haste, your_creatures}, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste.")],
    // "Target creature gets +2/+2 until end of turn" (CR 608.2b, 611.2a), as the sacrifice ability's whole effect.
    abilities: &[ability(SACRIFICE_THIS, effects::target_creature_gets::<2, 2>, "Sacrifice this enchantment: Target creature gets +2/+2 until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::FIRES_OF_YAVIMAYA
};
