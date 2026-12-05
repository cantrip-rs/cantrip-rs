use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_oracle as oracle;

/// "If you gained 3 or more life this turn" (CR 603.4, 119.3): the life the ability's controller has gained over the turn, however
/// many events it took and whatever life they lost beside it, asked as the end step begins and again as the ability resolves.
fn you_gained_three_or_more_life_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().life_gained(asker.controller) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of each end step, if you gained 3 or more life this turn, draw a card.",
    )
    .condition(you_gained_three_or_more_life_this_turn)],
    ..oracle::THE_GAFFER
};
