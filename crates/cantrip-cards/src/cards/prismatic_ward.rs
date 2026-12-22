use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    preventions: &[
        PreventionDef {
            hint: "prevents all damage that would be dealt to enchanted creature by sources of the chosen color",
            applies: prevention::enchanted_creature_from_sources_of_chosen_color,
            amount: PreventionAmount::All,
            then: None,
        },
    ],
    enters: Some(effects::enters_choosing_a_color),
    enchant: Some(targets::CREATURE),
    ..oracle::PRISMATIC_WARD
};
