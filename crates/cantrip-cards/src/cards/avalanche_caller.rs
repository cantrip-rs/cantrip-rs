use cantrip_api::*;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Target snow land you control becomes a 4/4 Elemental creature with hexproof and haste until end of turn. It's still a land." The
/// land keeps the types and abilities it had (CR 205.1b); the creature type is a word of this card's text (CR 612.2).
fn target_becomes_an_elemental_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    animate(g, item.object, land, &Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[elemental],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Hexproof, Keyword::Haste]),
        ability: None,
    }, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        target_becomes_an_elemental_this_turn,
        "{2}: Target snow land you control becomes a 4/4 Elemental creature with hexproof and haste until end of turn. It's still a land.",
    )
    .targets(&[targets::SNOW_LAND_YOU_CONTROL])],
    ..oracle::AVALANCHE_CALLER
};
