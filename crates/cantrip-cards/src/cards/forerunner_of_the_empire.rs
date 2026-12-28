use cantrip_api::*;
use cantrip_mechanics::triggers::{of_subtype_you_control_enters, THIS_ENTERS};
use cantrip_mechanics::{effects, lands, library, select};
use cantrip_oracle as oracle;

const ASK_SEARCH: Question = Question::new("SearchLibrary", "search your library for a Dinosaur card?", "Reveal it, then shuffle and put it on top", "Search", "Don't search");
const ASK_DAMAGE: Question = Question::new("Damage", "have {source} deal 1 damage to each creature?", "", "Deal damage", "Don't");

const DINOSAUR_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Dinosaur)]).called("Dinosaur");

/// "You may search your library for a Dinosaur card, reveal it, then shuffle and put that card on top." (CR 701.23): the
/// "may" is asked first, and a declined search shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK_SEARCH, DINOSAUR_CARD)
}

/// "You may have this creature deal 1 damage to each creature." (CR 608.2d, 120.2b, 113.7a): asked as this resolves; the
/// creature deals it as it last existed if it has left.
fn may_deal_one_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK_DAMAGE))? {
        effects::damage_each_creature_where(g, item, 1, |_, _| true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, search, "When this creature enters, you may search your library for a Dinosaur card, reveal it, then shuffle and put that card on top."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ lands::sub(Subtype::Dinosaur) }>),
            may_deal_one_to_each_creature,
            "Whenever a Dinosaur you control enters, you may have this creature deal 1 damage to each creature.",
        ),
    ],
    ..oracle::FORERUNNER_OF_THE_EMPIRE
};
