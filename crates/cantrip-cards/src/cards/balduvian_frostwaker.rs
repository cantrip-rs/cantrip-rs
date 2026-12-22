use cantrip_api::*;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Target snow land becomes a 2/2 blue Elemental creature with flying. It's still a land." The text names no duration, so the change
/// lasts as long as the land is on the battlefield (CR 611.2a; the ruling of 2006-07-15). The land keeps the types and abilities
/// it had (CR 205.1b); the color and the creature type are words of this card's text (CR 612.2).
fn target_becomes_a_flying_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    animate(g, item.object, land, &Animation {
        power: 2,
        toughness: 2,
        colors: Some(ColorSet::of(words.color(Color::Blue))),
        types: TypeSet::NONE,
        subtypes: &[words.subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Flying]),
        ability: None,
    }, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP),
        target_becomes_a_flying_elemental,
        "{U}, {T}: Target snow land becomes a 2/2 blue Elemental creature with flying. It's still a land.",
    )
    .targets(&[targets::SNOW_LAND])],
    ..oracle::BALDUVIAN_FROSTWAKER
};
