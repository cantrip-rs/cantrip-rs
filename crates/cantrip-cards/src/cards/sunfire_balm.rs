use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PreventDamage", "prevent the next 1 damage that would be dealt to that target this turn?", "", "Prevent it", "Don't");

/// "When you cycle this card, you may prevent the next 1 damage that would be dealt to any target this turn" (CR 603.5, 615.7):
/// asked as it resolves; declining changes nothing.
fn may_prevent_one_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    prevention::next_damage_to_target(g, item, 0, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], prevention::prevent_the_next_damage_to_first_target::<4>),
    granted_preventions: &[
        prevention::ANY_DAMAGE.text("Prevent the next 4 damage that would be dealt to any target this turn."),
        prevention::ANY_DAMAGE.text("prevent the next 1 damage that would be dealt to any target this turn"),
    ],
    abilities: &[
        triggers::cycling(mana("{1}{W}"), "Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_prevent_one_damage,
            "When you cycle this card, you may prevent the next 1 damage that would be dealt to any target this turn.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SUNFIRE_BALM
};
