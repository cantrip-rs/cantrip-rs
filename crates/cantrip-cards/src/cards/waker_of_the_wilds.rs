use cantrip_api::*;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature with haste. It's still a land."
/// (CR 122.1, 205.1b, 608.2h): X is the value paid for {X}, the counters go on the land first, and the base 0/0 of the animation
/// sits under them (CR 613.4). The animation states no duration, so it lasts as long as the land stays on the battlefield (CR 611.2a,
/// the 2017-09-29 ruling) - the type is added to the land's types, not set. The Elemental subtype is a word of this card's text (CR 612.2).
fn counters_then_animate_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(land, CounterKind::PlusOne, item.x as i32);
    g.end_sentence();
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    animate(g, item.object, land, &Animation {
        power: 0,
        toughness: 0,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[elemental],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    }, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{G}{G}"),
        counters_then_animate_land,
        "{X}{G}{G}: Put X +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature with haste. It's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::WAKER_OF_THE_WILDS
};
