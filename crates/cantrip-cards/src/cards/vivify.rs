use cantrip_api::*;
use cantrip_mechanics::{animate, effects, targets, Animation};
use cantrip_oracle as oracle;

/// "Target land becomes a 3/3 creature until end of turn. It's still a land. Draw a card." (CR 205.1b, 611.2a): the creature
/// has no color or creature type (the text names none), so the land keeps its own characteristics, as Balduvian Conjurer's
/// does. Nothing is animated or drawn if the land is no longer a legal target (CR 608.2b).
fn land_becomes_3_3_until_end_of_turn_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, land, &creature, Duration::EndOfTurn);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], land_becomes_3_3_until_end_of_turn_then_draw),
    ..oracle::VIVIFY
};
