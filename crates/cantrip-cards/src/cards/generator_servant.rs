use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(SACRIFICE_THIS),
        add_n(Mana::C, 2).only_for(ManaRestriction::GainsHaste),
        "{T}, Sacrifice this creature: Add {C}{C}. If any of that mana is spent on a creature spell, it gains haste until end of turn.",
    )],
    ..oracle::GENERATOR_SERVANT
};
