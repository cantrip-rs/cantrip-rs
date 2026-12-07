use cantrip_api::*;
use cantrip_mechanics::{
    effects::{self, ask_may},
    mana::enters_tapped,
    targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PutOnTop", "put the targeted creature card on top of your library?", "", "Put it on top", "Leave it");

/// "When this land enters, you may put target creature card from your graveyard on top of your library." (CR 603.3d, 608.2b):
/// the target is chosen as the ability goes on the stack; the "may" is asked as it resolves (an ability whose only
/// target is illegal does not resolve at all, CR 608.2b).
fn may_put_target_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::put_first_target_on_top_of_library(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        triggered(
            THIS_ENTERS,
            may_put_target_on_top,
            "When this land enters, you may put target creature card from your graveyard on top of your library.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    enters: Some(enters_tapped),
    ..oracle::MORTUARY_MIRE
};
