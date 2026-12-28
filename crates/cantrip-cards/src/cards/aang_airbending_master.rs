use cantrip_api::*;
use cantrip_mechanics::{airbend_targets, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You get an experience counter." (CR 122.1)
fn an_experience_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_experience(item.controller, 1);
    Ok(())
}

/// "Create a 1/1 white Ally creature token for each experience counter you have." (CR 608.2h): counted as this resolves.
fn an_ally_for_each_experience_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().player(item.controller).experience();
    tokens::create(g, item.controller, &tokens::ALLY, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, airbend_targets, "When Aang enters, airbend another target creature.").targets(&[targets::OTHER_CREATURE]),
        triggered(
            triggers::CREATURE_YOU_CONTROL_LEAVES_WITHOUT_DYING,
            an_experience_counter,
            "Whenever one or more creatures you control leave the battlefield without dying, you get an experience counter.",
        )
        .once_per_batch(),
        triggered(triggers::YOUR_UPKEEP, an_ally_for_each_experience_counter, "At the beginning of your upkeep, create a 1/1 white Ally creature token for each experience counter you have."),
    ],
    ..oracle::AANG_AIRBENDING_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
