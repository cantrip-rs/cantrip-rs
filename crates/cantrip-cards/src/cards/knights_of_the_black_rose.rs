use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you were the monarch as the turn began" (CR 603.4, 726.3): the last player to become the monarch before this turn.
fn you_were_the_monarch_as_the_turn_began(q: &dyn Query, asker: &Asker) -> bool {
    let turn = q.state().turn.number;
    q.history().all().iter().rev().filter(|r| r.turn < turn).find_map(|r| match r.event {
        Event::BecameMonarch { player } => Some(player),
        _ => None,
    }) == Some(asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            monarch::AN_OPPONENT_BECOMES_THE_MONARCH,
            effects::that_player_loses_life_you_gain_life::<2>,
            "Whenever an opponent becomes the monarch, if you were the monarch as the turn began, that player loses 2 life and you gain 2 life.",
        )
        .condition(you_were_the_monarch_as_the_turn_began),
    ],
    ..oracle::KNIGHTS_OF_THE_BLACK_ROSE
};
