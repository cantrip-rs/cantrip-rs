use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(
        TAP.and(life(3)),
        add(Mana::C).only_for(ManaRestriction::GainsLastingHaste),
        "{T}, Pay 3 life: Add {C}. If that mana is spent on a creature spell, it gains haste.",
    )],
    ..oracle::HALL_OF_THE_BANDIT_LORD
};
