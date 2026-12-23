use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static GAIN_THREE: Question = Question::new("GainLife", "gain 3 life?", "", "Gain 3 life", "Don't gain life").amount(3);

/// "You may gain 3 life" (CR 608.2d, 119.3): asked of the controller as this trigger resolves. Each of its two abilities asks
/// its own question, so a creature dying and a discard each get a choice.
fn may_gain_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GAIN_THREE))? {
        effects::gain_life(g, item, 3)?;
    }
    Ok(())
}

/// "Flying", then "Whenever a creature an opponent controls dies, you may gain 3 life" (CR 603.2) and "Whenever an opponent discards a
/// card, you may gain 3 life" (CR 701.9a): each creature and each card is an event of its own (CR 603.2c), and each trigger asks
/// once.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES, may_gain_three, "Whenever a creature an opponent controls dies, you may gain 3 life."),
        triggered(triggers::AN_OPPONENT_DISCARDS, may_gain_three, "Whenever an opponent discards a card, you may gain 3 life."),
    ],
    ..oracle::SANGROMANCER
};
