use cantrip_api::*;
use cantrip_mechanics::{effects, players, targets};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

const LET_THEM_DRAW: Question = Question::new(
    "Draw",
    "have Decoy Gambit's controller draw a card?",
    "If you don't, your creature it targets is returned to its owner's hand",
    "Let them draw",
    "Return it",
);

/// "For each opponent, choose up to one target creature that player controls, then return that creature to its owner's hand unless its
/// controller has you draw a card" (CR 601.2c, 608.2b, 101.4, 118.12a): the controller of each target still legal chooses in turn
/// order, knowing the choices made before; then you draw the cards, and then the other creatures are returned all at once (the
/// rulings). A player can't choose an impossible draw, and the draws chosen before it count (CR 121.2b, 121.3a, 608.2d).
fn return_each_unless_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures = targets::legal_objects(g, item);
    let choosing: Vec<PlayerId> = g.state().apnap().filter(|&p| creatures.iter().any(|&id| g.controller(id) == p)).collect();
    let mut returned = creatures.clone();
    let mut draws = 0;
    players::each_in_turn(g, &choosing, |g, player| {
        if !g.cant_draw(you, draws + 1) && effects::ask_may(g, player, item.object, Purpose::Ask(&LET_THEM_DRAW))? {
            draws += 1;
            returned.retain(|&id| g.controller(id) != player);
        }
        Ok(())
    })?;
    for _ in 0..draws {
        effects::draw(g, item, 1)?;
    }
    g.return_to_hand(&returned);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], return_each_unless_you_draw), ..oracle::DECOY_GAMBIT };
