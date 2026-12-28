use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Each Horror you control gains all activated abilities of target artifact an opponent controls until end of turn. You may spend
/// blue mana as though it were mana of any color to activate those abilities" (CR 611.2c, 609.4b): the Horrors its controller
/// controls as it resolves, this one among them, and the abilities the artifact has then.
/// "Horror" and "blue" are words of its text (CR 612.2).
fn aberrant_tinkering(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let (horror, blue) = (words.subtype(Subtype::Horror), words.color(Color::Blue).mana());
    let horrors: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.controller(id) == item.controller && g.chars(id).has_subtype(horror)).collect();
    instruction(g, |g| {
        for horror in horrors {
            g.gains_activated_abilities_of(item.object, horror, artifact, Some(blue), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        aberrant_tinkering,
        "Aberrant Tinkering \u{2014} When this creature enters and at the beginning of your upkeep, each Horror you control gains all activated abilities of target artifact an opponent controls until end of turn. You may spend blue mana as though it were mana of any color to activate those abilities.",
    )
    .targets(&[targets::ARTIFACT_AN_OPPONENT_CONTROLS])],
    ..oracle::GRELL_PHILOSOPHER
};
