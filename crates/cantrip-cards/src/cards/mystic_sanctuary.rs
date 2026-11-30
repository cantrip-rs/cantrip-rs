use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

const PUT_ON_TOP: Question =
    Question::new("PutOnTopOfLibrary", "put the targeted card from your graveyard on top of your library?", "", "Put it on top", "Leave it");

/// "When this land enters untapped, you may put target instant or sorcery card from your graveyard on top of your library."
/// (CR 603.3d, 603.5): the target is chosen as the trigger goes on the stack, and the "may" is asked as it resolves - which it
/// does only while the target is still a legal one (CR 608.2b); the card goes on top of its owner's library (CR 400.3).
fn may_put_target_on_top_of_your_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_ON_TOP))? {
        effects::put_first_target_on_top_of_library(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_UNTAPPED,
        may_put_target_on_top_of_your_library,
        "When this land enters untapped, you may put target instant or sorcery card from your graveyard on top of your library.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    // "This land enters tapped unless you control three or more other Islands." (CR 614.1d, 614.12)
    enters: Some(lands::enters_tapped_unless_you_control_three_or_more_other::<{ lands::sub(Subtype::Island) }>),
    ..oracle::MYSTIC_SANCTUARY
};
