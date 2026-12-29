use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Green spells and blue spells you cast cost {1} less to cast." (CR 601.2f, 118.7a): a spell of both colors once.
    cost_changes: &[cost_reduction::either_color_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Green) }, { cost_reduction::color(Color::Blue) }>],
    ..oracle::SUNSCAPE_FAMILIAR
};
