use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SoldierToken", "create a 1/1 white Soldier creature token?", "", "Create it", "Don't");

/// "You may create a 1/1 white Soldier creature token" (CR 603.5): asked as the trigger resolves; declining creates nothing.
fn may_create_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    tokens::create_a_soldier(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{W}"), "Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_create_a_soldier,
            "When you cycle this card, you may create a 1/1 white Soldier creature token.",
        ),
        triggered(triggers::THIS_DIES, may_create_a_soldier, "When this creature dies, you may create a 1/1 white Soldier creature token."),
    ],
    ..oracle::BANT_SOJOURNERS
};
