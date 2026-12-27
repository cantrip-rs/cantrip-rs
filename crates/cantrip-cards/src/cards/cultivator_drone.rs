use cantrip_api::*;
use cantrip_mechanics::devoid;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[mana_ability(
        TAP,
        add(Mana::C).only_for(ManaRestriction::Colorless),
        "{T}: Add {C}. Spend this mana only to cast a colorless spell, activate an ability of a colorless permanent, or pay a cost that contains {C}. ({C} represents colorless mana.)",
    )],
    ..oracle::CULTIVATOR_DRONE
};
