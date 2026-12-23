use cantrip_api::*;
use cantrip_mechanics::{extort, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you gained 4 or more life this turn" (CR 603.4, 119.3): the intervening "if" of the end step trigger, the controller's life
/// gained over the turn, asked as the event happens and again as the ability resolves.
fn you_gained_four_or_more_life_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().life_gained(asker.controller) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        triggered(
            triggers::EACH_END_STEP,
            |g, item| tokens::investigate(g, item.controller),
            "At the beginning of each end step, if you gained 4 or more life this turn, investigate.",
        )
        .condition(you_gained_four_or_more_life_this_turn),
    ],
    ..oracle::SYNDICATE_HEAVY
};
