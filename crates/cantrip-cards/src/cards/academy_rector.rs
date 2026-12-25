use cantrip_api::*;
use cantrip_mechanics::effects::may_exile_it;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileAcademyRector",
    "exile Academy Rector to search your library for an enchantment card?",
    "That card is put onto the battlefield, then your library is shuffled",
    "Exile it",
    "Don't",
);

/// "When this creature dies, you may exile it. If you do, search your library for an enchantment card, put that card onto the
/// battlefield, then shuffle" (CR 603.10a, 608.2d, 118.12): the card is exiled from the graveyard only if the player chose to and it
/// is still there when the ability resolves (`may_exile_it`). The enchantment is put onto the battlefield - an Aura attaches to an
/// object chosen as it enters (CR 303.4f), not by targeting - and a quality search may be left unfound (CR 701.23b).
fn exile_it_to_put_an_enchantment_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if may_exile_it(g, item, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, select::ENCHANTMENT_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_to_put_an_enchantment_onto_the_battlefield,
        "When this creature dies, you may exile it. If you do, search your library for an enchantment card, put that card onto the battlefield, then shuffle.",
    )],
    ..oracle::ACADEMY_RECTOR
};
