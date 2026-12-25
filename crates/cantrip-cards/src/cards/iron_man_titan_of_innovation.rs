use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Noncreature artifact" you control, for the sacrifice (CR 701.21a): an artifact permanent that is not a creature.
fn noncreature_artifact(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.chars(id).is(CardType::Artifact) && !q.chars(id).is(CardType::Creature))
}

const NONCREATURE_ARTIFACT: Selection = Selection::of(select::up_to(1), &[part(&(noncreature_artifact as SelectFn), 0, "")]).called("noncreature artifact");

/// "Whenever Iron Man attacks, create a Treasure token, then you may sacrifice a noncreature artifact. If you do, search your
/// library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield
/// tapped, then shuffle." (CR 701.21a, 608.2c, 202.3.) The mana value is the one the sacrificed artifact last had, so a Treasure
/// (mana value 0) fetches a mana value 1 artifact card.
fn treasure_then_sacrifice_to_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create_treasure(g, you)?;
    let Some(&sacrificed) = effects::may_sacrifice(g, you, item.object, NONCREATURE_ARTIFACT)?.objects().first() else {
        return Ok(());
    };
    let value = history::mana_value_of_sacrificed_permanent(g, sacrificed) + 1;
    library::find_to_battlefield(g, you, item.object, select::ARTIFACT_CARD.with(select::mana_value_exactly(value)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        treasure_then_sacrifice_to_search,
        "Genius Industrialist \u{2014} Whenever Iron Man attacks, create a Treasure token, then you may sacrifice a noncreature artifact. If you do, search your library for an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::IRON_MAN_TITAN_OF_INNOVATION
};
