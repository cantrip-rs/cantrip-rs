use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::either_color_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::White) }, { cost_reduction::color(Color::Black) }>],
    ..oracle::STORMSCAPE_FAMILIAR
};
