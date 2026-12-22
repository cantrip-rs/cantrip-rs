use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any number of target opponents each discard their hands, then draw seven cards. Draw a card." The opponents still legal act in
/// turn order from the active player (CR 101.4). With no opponent targeted you still draw; with every chosen one illegal the
/// spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legal = targets::legal_players(g, item);
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|player| legal.contains(player)).collect();
    effects::players_discard_hands_then_draw_seven(g, &opponents);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT.between(0, TargetSpec::ANY_NUMBER).labelled("Opponents who each discard their hand and draw seven")], effect),
    ..oracle::WHEEL_AND_DEAL
};
