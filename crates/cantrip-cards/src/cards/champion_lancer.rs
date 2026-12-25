use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    preventions: &[
        PreventionDef {
            hint: "prevents all damage that would be dealt to this creature by creatures",
            applies: prevention::damage_to_this_by_a_creature,
            amount: PreventionAmount::All,
            then: None,
        },
    ],
    ..oracle::CHAMPION_LANCER
};
