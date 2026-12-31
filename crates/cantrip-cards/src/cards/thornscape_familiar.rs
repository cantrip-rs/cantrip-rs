use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Red spells and white spells you cast cost {1} less to cast." (CR 601.2f, 118.7a).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_color_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Red) }, { cost_reduction::color(Color::White) }>],
    ..oracle::THORNSCAPE_FAMILIAR
};
