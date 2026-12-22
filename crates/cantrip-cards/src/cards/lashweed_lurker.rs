use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

const MAY_PUT_ON_TOP: Question = Question::new("PutOnTop", "put the targeted permanent on top of its owner's library?", "", "Put it on top", "Don't put it");

/// "You may put target nonland permanent on top of its owner's library." (CR 608.2d, 400.7): asked as the ability resolves, and only
/// if the first target is still legal (CR 608.2b).
fn may_put_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_PUT_ON_TOP))? {
        effects::put_first_target_on_top_of_library(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{G}{U}"), targets::filters::creature, "Emerge {5}{G}{U}")],
    abilities: &[triggered(
        CAST_THIS_SPELL,
        may_put_on_top_of_library,
        "When you cast this spell, you may put target nonland permanent on top of its owner's library.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::LASHWEED_LURKER
};
