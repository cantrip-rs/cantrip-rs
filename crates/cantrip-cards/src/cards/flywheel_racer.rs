use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color. Activate only if this permanent is a creature.")
            .condition(effects::this_is_a_creature),
        crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::FLYWHEEL_RACER
};
