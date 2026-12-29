use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Each spell you cast that's red or green costs {1} less to cast" (CR 601.2f, 118.7a): a spell that is both costs {1} less once
/// (the ruling of 2021-06-18).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_color_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Red) }, { cost_reduction::color(Color::Green) }>],
    ..oracle::GOBLIN_ANARCHOMANCER
};
