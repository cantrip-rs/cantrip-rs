use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library};
use cantrip_oracle as oracle;

/// "For each player, ... up to one target nonland permanent that player controls" (CR 601.2c, 115.1).
const FOR_EACH_PLAYER: TargetSpec =
    targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.between(0, TargetSpec::EACH_PLAYER).labelled("Nonland permanent {player} controls to exile");

/// "For each player, exile up to one target nonland permanent that player controls. For each permanent exiled this way, its controller cloaks
/// the top card of their library." (CR 608.2b, 608.2h, 101.4, 701.58a): the targets still legal are exiled together; whoever last
/// controlled one that was exiled, a token too, cloaks, all of them at once. A player with an empty library cloaks nothing.
fn exile_and_cloak(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    let moved = g.exile_all(&chosen);
    let controllers: Vec<PlayerId> = g.permanents_left(&moved).into_iter().map(|permanent| g.controller(permanent)).collect();
    let cards: Vec<(ObjectId, PlayerId)> = g
        .state()
        .apnap()
        .filter(|player| controllers.contains(player))
        .filter_map(|player| top_of_library(g, player, 1).first().map(|&card| (card, player)))
        .collect();
    g.put_all_onto_battlefield_face_down_under(&cards, FaceDown::Cloaked)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[FOR_EACH_PLAYER], exile_and_cloak),
    ..oracle::UNEXPLAINED_ABSENCE
};
