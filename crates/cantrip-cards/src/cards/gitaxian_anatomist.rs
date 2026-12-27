use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const TAP_IT: Question = Question::new("TapGitaxianAnatomist", "tap Gitaxian Anatomist to proliferate?", "", "Tap it", "Don't tap");

/// "When this creature enters, you may tap it. If you do, proliferate." (CR 701.26a, 701.34a, 603.5): the "may" is asked as the
/// ability resolves. An Anatomist that has left the battlefield, or is already tapped, cannot be tapped, so nothing is asked and
/// nothing proliferates. Tapping it is a choice, not a cost.
fn tap_it_then_proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) || g.obj(item.object).tapped {
        return Ok(());
    }
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TAP_IT))? {
        return Ok(());
    }
    g.tap(item.object);
    effects::proliferate(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tap_it_then_proliferate,
        "When this creature enters, you may tap it. If you do, proliferate.",
    )],
    ..oracle::GITAXIAN_ANATOMIST
};
