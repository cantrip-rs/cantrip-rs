use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents 1 of the damage",
        applies: prevention::a_source_an_opponent_controls_would_damage_you,
        amount: PreventionAmount::Specific(prevention::prevent_this_many::<1>),
        then: None,
    }],
    ..oracle::PROTECTION_OF_THE_HEKMA
};
