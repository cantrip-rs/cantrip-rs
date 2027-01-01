use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Search your library for an Aura card that could enchant it" (CR 701.23a): one that could enchant this creature as it is, or as it
/// last was on the battlefield (the ruling; CR 608.2h, `Game::could_enchant`); none need be found (CR 701.23b). "If this creature is
/// still on the battlefield, put that Aura card onto the battlefield attached to it. Otherwise, reveal the Aura card and put it into
/// your hand. Then shuffle." (CR 303.4f, 701.20a, 701.24a): one that can't enter stays in the library.
fn find_an_aura_for_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, this) = (item.controller, item.object);
    let aura = g.words(this).subtype(Subtype::Aura);
    let shown = library::searched_cards(g, you);
    let eligible: Vec<ObjectId> = shown.iter().copied().filter(|&card| g.chars(card).has_subtype(aura) && g.could_enchant(card, you, this)).collect();
    let rule = Selection::listed(select::up_to(1), &shown, eligible).called("Aura");
    let here = g.is_on_battlefield(this);
    let found = library::search(g, you, you, this, if here { SearchDestination::Battlefield } else { SearchDestination::Hand }, rule)?;
    if here {
        for &card in &found {
            g.put_onto_battlefield_attached(card, you, this)?;
        }
    } else {
        g.reveal(you, &found);
        library::put_found_into_hand(g, you, &found, true);
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        find_an_aura_for_it,
        "When this creature enters, search your library for an Aura card that could enchant it. If this creature is still on the battlefield, put that Aura card onto the battlefield attached to it. Otherwise, reveal the Aura card and put it into your hand. Then shuffle.",
    )],
    ..oracle::AURATOUCHED_MAGE
};
