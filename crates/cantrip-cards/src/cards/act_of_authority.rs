use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile target artifact or enchantment. If you do, its controller gains control of this enchantment" (CR 608.2c, 608.2h):
/// whoever controlled the target as it was exiled.
fn may_exile_target_then_its_controller_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Exile", "exile the target?", "", "Exile it", "Leave it");
    let Some(it) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(it);
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&QUESTION))? {
        return Ok(());
    }
    g.exile(it);
    g.end_sentence();
    g.gain_control(item.object, item.object, controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_exile_first_target,
            "When this enchantment enters, you may exile target artifact or enchantment.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
        triggered(
            triggers::YOUR_UPKEEP,
            may_exile_target_then_its_controller_gains_control_of_this,
            "At the beginning of your upkeep, you may exile target artifact or enchantment. If you do, its controller gains control of this enchantment.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    ],
    ..oracle::ACT_OF_AUTHORITY
};
