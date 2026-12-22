use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{delayed, lands, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a Time Lord creature card. Put that card onto the battlefield and
/// the rest on the bottom of your library in a random order" (CR 701.20): "you" is the player who controlled the creature
/// as it died (CR 603.3a). A creature card with changeling is a Time Lord in the library too (CR 702.73a, 604.3). The type is read
/// by the words of the text that granted this ability (CR 612.2). A library holding no such card is revealed whole and put
/// back in a random order.
fn reveal_a_time_lord(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let time_lord = g.words(item.object).subtype(Subtype::TimeLord);
    let (found, rest) = library::reveal_until(g, you, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && chars.has_subtype(time_lord)
    });
    if let Some(card) = found {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::TimeLord) }>)],
        delayed::first_target_gains_its_delayed_ability_until_end_of_turn,
    ),
    delayed: &[triggered(
        THIS_DIES,
        reveal_a_time_lord,
        "When this creature dies, reveal cards from the top of your library until you reveal a Time Lord creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::TIME_LORD_REGENERATION
};
