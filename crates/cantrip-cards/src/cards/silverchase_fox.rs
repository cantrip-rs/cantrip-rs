use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(Cost::mana(mana("{1}{W}")).and(SACRIFICE_THIS), effects::exile_first_target, "{1}{W}, Sacrifice this creature: Exile target enchantment.")
        .targets(&[targets::ENCHANTMENT])],
    ..oracle::SILVERCHASE_FOX
};
