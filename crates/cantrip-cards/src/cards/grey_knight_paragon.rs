use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy target attacking creature. If that creature is a Demon, exile it instead." (CR 701.8a, 614.1a): what it is as the ability
/// resolves, the word Demon read through this card's text (CR 612.2). Exiling it is no destruction, so indestructible doesn't stop it.
fn banish(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let demon = g.words(item.object).subtype(Subtype::Demon);
    if g.chars(creature).has_subtype(demon) {
        g.exile(creature);
    } else {
        g.destroy(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        banish,
        "Rites of Banishment \u{2014} When this creature enters, destroy target attacking creature. If that creature is a Demon, exile it instead.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::GREY_KNIGHT_PARAGON
};
