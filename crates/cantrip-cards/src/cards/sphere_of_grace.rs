use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

const BLACK: u8 = ColorSet::of(Color::Black).0;

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents 2 of the damage",
        applies: prevention::a_source_of_colors_would_damage_you::<BLACK>,
        amount: PreventionAmount::Specific(prevention::prevent_this_many::<2>),
        then: None,
    }],
    ..oracle::SPHERE_OF_GRACE
};
