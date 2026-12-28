use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_sacrifices_a_greatest_creature_or_planeswalker),
    ways: &[way(Cost::sacrifice(1, targets::filters::nontoken_creature_of_color::<{ cost_reduction::color(Color::Black) }>), ZoneKind::Hand, "Sacrifice a nontoken black creature")],
    ..oracle::FLARE_OF_MALICE
};
