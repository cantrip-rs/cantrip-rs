use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(mana::add_one_mana_of_any_type_a_land_you_control_could_produce),
        "{T}: Add one mana of any type that a land you control could produce.",
    )],
    ..oracle::REFLECTING_POOL
};
