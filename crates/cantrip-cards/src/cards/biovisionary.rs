use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "If you control four or more creatures named Biovisionary" (CR 603.4): the intervening "if" of the end-step trigger, asked as the
/// end step begins and again as the ability resolves (CR 201.2a: the names are read as they are then).
fn you_control_four_or_more_biovisionaries(q: &dyn Query, asker: &Asker) -> bool {
    q.state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature) && library::object_names(q, id).contains(&"Biovisionary"))
        .count()
        >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        effects::you_win_the_game,
        "At the beginning of the end step, if you control four or more creatures named Biovisionary, you win the game.",
    )
    .condition(you_control_four_or_more_biovisionaries)],
    ..oracle::BIOVISIONARY
};
