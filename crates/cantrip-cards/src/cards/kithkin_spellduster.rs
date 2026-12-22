use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(Cost::mana(mana("{1}{W}")).and(SACRIFICE_THIS), effects::destroy_first_target, "{1}{W}, Sacrifice this creature: Destroy target enchantment.")
            .targets(&[targets::ENCHANTMENT]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::KITHKIN_SPELLDUSTER
};
