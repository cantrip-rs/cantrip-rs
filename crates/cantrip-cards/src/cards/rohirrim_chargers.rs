use cantrip_api::*;
use cantrip_mechanics::{exert, library, triggers::YOU_EXERT_A_CREATURE};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal an Equipment card. Put that card onto the battlefield attached
/// to that creature, then put the rest on the bottom of your library in a random order." (CR 701.20, 301.5e): the subtype is
/// read through the words of the text (CR 612). An Equipment that can't be attached to the exerted creature, one that has left
/// the battlefield included, still enters, attached to nothing. With no Equipment card the whole library is revealed.
fn equip_the_exerted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let equipment = g.words(item.object).subtype(Subtype::Equipment);
    let (found, rest) = library::reveal_until(g, player, &|q, card| q.chars(card).has_subtype(equipment));
    if let (Some(card), Some(creature)) = (found, item.subject.object()) {
        g.put_onto_battlefield_attached(card, player, creature)?;
    }
    library::rest_to_bottom_in_random_order(g, player, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        exert::may_exert_as_it_attacks("You may exert this creature as it attacks."),
        triggered(
            YOU_EXERT_A_CREATURE,
            equip_the_exerted_creature,
            "Whenever you exert a creature, reveal cards from the top of your library until you reveal an Equipment card. Put that card onto the battlefield attached to that creature, then put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::ROHIRRIM_CHARGERS
};
