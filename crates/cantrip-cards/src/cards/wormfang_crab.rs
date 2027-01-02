use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

/// "An opponent chooses a permanent you control other than this creature and exiles it" (CR 608.2d, 607.2a): the opponent is one of
/// your choice, the permanent the one they name, not a target; it is remembered as exiled with this creature. If this creature has
/// already left, the permanent is exiled all the same and nothing returns it: the other ability has triggered by then.
fn an_opponent_exiles_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| id != item.object).collect();
    if let Some(chosen) = choose::opponent_chooses_one(g, you, item.object, Purpose::Exile, others)? {
        // The opponent exiles it, whichever of them chose (CR 608.2c, 101.2).
        let Some(opponent) = g.state().opponents(you).next() else { return Ok(()) };
        g.exile_with_by(opponent, &[chosen], g.linked(item));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            an_opponent_exiles_one,
            "When this creature enters, an opponent chooses a permanent you control other than this creature and exiles it.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.",
        ),
    ],
    ..oracle::WORMFANG_CRAB
};
