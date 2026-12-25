use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an artifact spell, you may untap target creature." (CR 603.2, 608.2c, 701.26b): the target is checked
/// when the trigger resolves, and the controller is asked before the untap, so a declined or no-longer-legal target stays as it is.
fn may_untap_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.can_untap(creature) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&UNTAP_QUESTION))? {
        g.untap(creature);
    }
    Ok(())
}

static UNTAP_QUESTION: Question = Question::new(
    "UntapTargetCreature",
    "untap the targeted creature?",
    "",
    "Untap it",
    "Leave it tapped",
);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_SPELL_YOU_CAST,
        may_untap_target_creature,
        "Whenever you cast an artifact spell, you may untap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MIRRAN_SPY
};
