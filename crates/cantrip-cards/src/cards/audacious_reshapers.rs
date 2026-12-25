use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal an artifact card. Put that card onto the battlefield and the rest on the
/// bottom of your library in a random order. This creature deals damage to you equal to the number of cards revealed this way."
/// (CR 701.20a, 120.3a): the artifact card is one of the cards counted, and with no artifact card in the library every card is.
fn reveal_until_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (artifact, others) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Artifact));
    if let Some(card) = artifact {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &others);
    let revealed = artifact.iter().count() + others.len();
    g.damage(item.object, Target::Player(you), revealed as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::artifact)),
        reveal_until_artifact,
        "{T}, Sacrifice an artifact: Reveal cards from the top of your library until you reveal an artifact card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. This creature deals damage to you equal to the number of cards revealed this way.",
    )],
    ..oracle::AUDACIOUS_RESHAPERS
};
