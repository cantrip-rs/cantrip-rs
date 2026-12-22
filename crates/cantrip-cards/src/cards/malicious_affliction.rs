use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopyThisSpell", "copy this spell?", "You may choose a new target for the copy", "Copy it", "Don't copy");

/// "Morbid — When you cast this spell, if a creature died this turn, you may copy Malicious Affliction and may choose a new target
/// for the copy." (CR 603.4, 707.10c): the intervening "if" is checked as the cast trigger goes on the stack and again as it
/// resolves; the copy is made, not cast, so it does not copy itself. A copy may have new targets chosen for it (CR 707.10c).
fn copy_this_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.copy_spell(item.object, item.controller, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effects::destroy_first_target),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_this_spell,
        "Morbid \u{2014} When you cast this spell, if a creature died this turn, you may copy Malicious Affliction and may choose a new target for the copy.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::MALICIOUS_AFFLICTION
};
