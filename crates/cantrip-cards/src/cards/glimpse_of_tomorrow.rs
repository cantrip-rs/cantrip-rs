use cantrip_api::*;
use cantrip_mechanics::{effects::moved_this_way, library, suspend, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Shuffle all permanents you own into your library, then reveal that many cards from the top of your library. Put all non-Aura
/// permanent cards revealed this way onto the battlefield, then do the same for Aura cards, then put the rest on the bottom of
/// your library in a random order." (CR 701.24, 701.20, 303.4f): the permanents you own, whoever controls them, tokens too, and
/// every one that moved is counted, wherever it ended up (`moved_this_way`). The Auras come second, so that they can enchant
/// what came first; one that can enchant nothing stays in the library and goes to the bottom with the rest.
fn glimpse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let owned: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).owner == you).collect();
    let shuffled_in = moved_this_way(g, &owned, |g| {
        g.put_into_library(&owned, LibraryPlace::ShuffledIn);
    });
    if owned.is_empty() {
        g.shuffle(you);
    }
    g.end_sentence();
    let revealed = top_of_library(g, you, shuffled_in.len());
    g.reveal(you, &revealed);
    let (auras, others): (Vec<ObjectId>, Vec<ObjectId>) =
        revealed.iter().copied().filter(|&card| targets::is_permanent_card(&g.chars(card))).partition(|&card| g.chars(card).has_subtype(Subtype::Aura));
    for batch in [others, auras] {
        g.end_sentence();
        g.put_all_onto_battlefield(&batch.into_iter().map(|card| (card, you)).collect::<Vec<_>>())?;
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

/// It has no mana cost, so it can't be cast but by suspend (CR 202.1b, 702.62a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], glimpse),
    abilities: &[suspend::ability(mana("{R}{R}"), "Suspend 3\u{2014}{R}{R}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{R}{R}") }),
    ..oracle::GLIMPSE_OF_TOMORROW
};
