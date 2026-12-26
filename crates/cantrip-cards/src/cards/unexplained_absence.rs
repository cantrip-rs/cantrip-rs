use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library};
use cantrip_oracle as oracle;

/// "For each player" is the controller (a slot of their own) and each opponent (a slot each, in seat order).
const YOUR_OWN: TargetSpec = target(targets::nonland_permanent_you_control_filter).between(0, 1).labelled("Nonland permanent you control to exile");
const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT.labelled("Nonland permanent {player} controls to exile");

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
    spell: spell(&[YOUR_OWN, FOR_EACH_OPPONENT], exile_and_cloak),
    ..oracle::UNEXPLAINED_ABSENCE
};
