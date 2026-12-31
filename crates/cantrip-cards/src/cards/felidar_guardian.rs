use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_target_0, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const MAY_FLICKER: Question = Question::new("MayExileAndReturn", "exile the target permanent, then return it?", "", "Exile and return it", "Leave it");

/// "You may exile another target permanent you control, then return that card to the battlefield under its owner's control."
/// (CR 603.5, 608.2d): asked as the ability resolves, if the target is still legal; a token doesn't come back (CR 111.7).
fn may_exile_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_FLICKER))? {
        return Ok(());
    }
    exile_and_return_target_0(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_exile_and_return,
        "When this creature enters, you may exile another target permanent you control, then return that card to the battlefield under its owner's control.",
    )
    .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL])],
    ..oracle::FELIDAR_GUARDIAN
};
