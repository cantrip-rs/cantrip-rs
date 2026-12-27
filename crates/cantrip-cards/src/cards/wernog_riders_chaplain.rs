use cantrip_api::*;
use cantrip_mechanics::{effects, players, tokens, triggers};
use cantrip_oracle as oracle;

const INVESTIGATE: Question = Question::new(
    "Investigate",
    "investigate?",
    "If you do, you create a Clue token and Wernog's controller investigates one more time; if you don't, you lose 1 life",
    "Investigate",
    "Lose 1 life",
);

/// "Each opponent may investigate. Each opponent who doesn't loses 1 life. You investigate X times, where X is one plus the number of
/// opponents who investigated this way." (CR 101.4, 608.2d): the opponents choose in turn order, each knowing the choices before
/// theirs, then those who chose to do so. The investigations are one after another (CR 701.16a).
fn each_opponent_may_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != you).collect();
    let (mut investigators, mut others) = (Vec::new(), Vec::new());
    players::each_in_turn(g, &opponents, |g, player| {
        let list = if effects::ask_may(g, player, item.object, Purpose::Ask(&INVESTIGATE))? { &mut investigators } else { &mut others };
        list.push(player);
        Ok(())
    })?;
    for &player in &investigators {
        tokens::investigate(g, player)?;
    }
    g.lose_life_together(&others.iter().map(|&player| (player, 1)).collect::<Vec<_>>());
    for _ in 0..=investigators.len() {
        tokens::investigate(g, you)?;
    }
    Ok(())
}

/// "Partner\u{2014}Friends forever" is a rule of deck construction (CR 702.124a, 702.124i) and does nothing in a game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_LEAVES,
        each_opponent_may_investigate,
        "When Wernog, Rider's Chaplain enters or leaves the battlefield, each opponent may investigate. Each opponent who doesn't loses 1 life. You investigate X times, where X is one plus the number of opponents who investigated this way.",
    )],
    ..oracle::WERNOG_RIDERS_CHAPLAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
