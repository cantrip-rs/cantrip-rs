use cantrip_api::*;
use cantrip_mechanics::{choose, tokens, triggers};
use cantrip_oracle as oracle;

/// "An opponent gains control of it" (CR 608.2d, 611.2a): the Horse's controller chooses which as the ability resolves.
fn an_opponent_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if let Some(opponent) = choose::player_about(g, item.controller, item.object, opponents, "GainControlOf", item.object)? {
        g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    }
    Ok(())
}

/// "Each opponent creates a 1/1 white Soldier creature token" (CR 111.2): the opponents of the Horse's controller then, whoever owns it.
fn each_opponent_creates_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::each_opponent_creates(g, item, &tokens::SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            an_opponent_gains_control_of_this,
            "When this creature enters, an opponent gains control of it.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            each_opponent_creates_a_soldier,
            "At the beginning of your upkeep, each opponent creates a 1/1 white Soldier creature token.",
        ),
    ],
    ..oracle::AKROAN_HORSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
