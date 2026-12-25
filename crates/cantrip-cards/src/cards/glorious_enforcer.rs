use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have more life than an opponent" (CR 603.4): one opponent with less life than you is enough, read as the condition
/// is checked both when the trigger happens and as it resolves. Survival Cache reads the same comparison.
fn you_have_more_life_than_an_opponent(q: &dyn Query, asker: &Asker) -> bool {
    let state = q.state();
    state.opponents(asker.controller).any(|opponent| state.player(opponent).life < state.player(asker.controller).life)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike),
        "At the beginning of each combat, if you have more life than an opponent, this creature gains double strike until end of turn.",
    )
    .condition(you_have_more_life_than_an_opponent)],
    ..oracle::GLORIOUS_ENFORCER
};
