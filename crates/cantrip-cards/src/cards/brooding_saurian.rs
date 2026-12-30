use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each player gains control of all nontoken permanents they own" (CR 111.1): a token stays with whoever controls it, and a nontoken
/// permanent that is a copy goes home.
fn each_player_gains_control_of_their_nontoken_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_gains_control_of_those_they_own(g, item, |g, id| !g.obj(id).token)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        each_player_gains_control_of_their_nontoken_permanents,
        "At the beginning of each end step, each player gains control of all nontoken permanents they own.",
    )],
    ..oracle::BROODING_SAURIAN
};
