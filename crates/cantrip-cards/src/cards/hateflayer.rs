use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}, {Q}"),
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "{2}{R}, {Q}: This creature deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HATEFLAYER
};
