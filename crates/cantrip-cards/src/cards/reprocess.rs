use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_oracle as oracle;

/// "Artifacts, creatures, and/or lands" (CR 205.2a): a permanent of any of these types, however many of them it has.
fn artifact_creature_or_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Land)
    })
}
const ARTIFACT_CREATURE_OR_LAND: Part = part(&(artifact_creature_or_land as SelectFn), 0, "");

/// "Sacrifice any number of artifacts, creatures, and/or lands. Draw a card for each permanent sacrificed this way." (CR
/// 701.21a, 608.2d): chosen as the spell resolves and sacrificed together; a card for each permanent that was sacrificed, one
/// of two types once, none for none.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let permanents = g.permanents_of(you);
    let rule = Selection::of(select::ANY_NUMBER, &[ARTIFACT_CREATURE_OR_LAND]).called("artifact, creature, or land");
    let chosen = choose::select(g, you, item.object, Purpose::Sacrifice, permanents, rule)?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    g.draw(you, sacrificed as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::REPROCESS };
