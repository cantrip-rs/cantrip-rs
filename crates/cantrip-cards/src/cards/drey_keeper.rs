use cantrip_api::*;
use cantrip_mechanics::{pump, tokens, triggers};
use cantrip_oracle as oracle;

fn create_two_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SQUIRREL, 2)?;
    Ok(())
}

/// "Squirrels you control get +1/+0 and gain menace until end of turn." (CR 611.2c, 702.111): the Squirrel permanents the
/// ability's controller controls as it resolves, creature or not, and none that comes later.
fn squirrels_get_plus_one_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let squirrel = g.words(item.object).subtype(Subtype::Squirrel);
    let squirrels: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(squirrel)).collect();
    instruction(g, |g| {
        for id in squirrels {
            pump(g, item.object, id, 1, 0);
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Menace])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_two_squirrels, "When this creature enters, create two 1/1 green Squirrel creature tokens."),
        ability(cost("{3}{B}"), squirrels_get_plus_one_and_menace, "{3}{B}: Squirrels you control get +1/+0 and gain menace until end of turn."),
    ],
    ..oracle::DREY_KEEPER
};

/// The Squirrel tokens it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
