use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets::filters, top_of_library};
use cantrip_oracle as oracle;

/// "{1}, {T}, Sacrifice another artifact: Reveal the top eight cards of your library. Put up to two noncreature artifact cards with total
/// mana value less than or equal to the sacrificed artifact's mana value from among them onto the battlefield and the rest on the
/// bottom of your library in a random order." The sacrifice is a cost (CR 118.3), so the artifact is gone before this resolves; its
/// mana value is its last-known one (CR 608.2h, as Birthing Pod reads a sacrificed creature's). The chosen cards are picked from the
/// noncreature artifact cards among the eight, and may be none. The revealed cards stay in the library until one is put onto the
/// battlefield (CR 701.20b), and the rest go to the bottom in a random order (`library::rest_to_bottom_in_random_order`).
fn reveal_eight_and_put_up_to_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let most = g.mana_value(sacrificed);
    let revealed = top_of_library(g, you, 8);
    g.reveal(you, &revealed);
    g.end_sentence();
    let candidates: Vec<ObjectId> = revealed.iter().copied().filter(|&card| g.chars(card).is(CardType::Artifact) && !g.chars(card).is(CardType::Creature)).collect();
    let rule = select::cards(select::up_to(2)).with(select::total_mana_value_at_most(most));
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, candidates, rule)?;
    let puts: Vec<(ObjectId, PlayerId)> = chosen.iter().map(|&card| (card, you)).collect();
    g.put_all_onto_battlefield(&puts)?;
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}").and(sacrifice(1, filters::another_artifact)),
        reveal_eight_and_put_up_to_two,
        "{1}, {T}, Sacrifice another artifact: Reveal the top eight cards of your library. Put up to two noncreature artifact cards with total mana value less than or equal to the sacrificed artifact's mana value from among them onto the battlefield and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SMELTING_VAT
};
