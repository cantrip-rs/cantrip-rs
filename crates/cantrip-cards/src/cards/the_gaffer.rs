use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::history::you_gained_three_or_more_life_this_turn;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of each end step, if you gained 3 or more life this turn, draw a card.",
    )
    .condition(you_gained_three_or_more_life_this_turn)],
    ..oracle::THE_GAFFER
};
