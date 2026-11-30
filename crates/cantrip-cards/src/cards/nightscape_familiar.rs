use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_color_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Blue) }, { cost_reduction::color(Color::Red) }>],
    abilities: &[ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature.")],
    ..oracle::NIGHTSCAPE_FAMILIAR
};
