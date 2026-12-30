use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If that creature is attacking, you may put it on top of its owner's library instead." (CR 608.2d): asked only of an
/// attacking creature, its caster choosing between the library and the hand.
const PUT_ON_TOP: Question = Question::new(
    "SweepAwayPutOnTop",
    "put the attacking creature on top of its owner's library instead?",
    "Otherwise it returns to its owner's hand",
    "Put it on top",
    "Return it to hand",
);

/// "Return target creature to its owner's hand. If that creature is attacking, you may put it on top of its owner's library
/// instead." (CR 400.3, 400.7, 608.2b, 608.2d): a creature that has become an illegal target is not moved at all (CR 608.2b).
/// Put on top, it is put into its owner's library, not its controller's (CR 400.3).
fn return_or_put_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let attacking = g.is_attacking(creature);
    if attacking && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_ON_TOP))? {
        g.put_into_library(&[creature], LibraryPlace::Top);
    } else {
        g.return_to_hand(&[creature]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], return_or_put_on_top), ..oracle::SWEEP_AWAY };
