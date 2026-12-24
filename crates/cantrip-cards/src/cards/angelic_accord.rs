use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you gained 4 or more life this turn" (CR 603.4, 119.3): all the life you gained over the turn, in however many events and
/// whatever you lost beside it, asked as each end step begins and again as the ability resolves.
fn you_gained_four_or_more_life_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().life_gained(asker.controller) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        tokens::create_a_white_flying_angel,
        "At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying.",
    )
    .condition(you_gained_four_or_more_life_this_turn)],
    ..oracle::ANGELIC_ACCORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
