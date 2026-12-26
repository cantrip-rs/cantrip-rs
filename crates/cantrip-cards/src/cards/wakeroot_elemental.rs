use cantrip_api::*;
use cantrip_mechanics::{animate, targets, Animation};
use cantrip_oracle as oracle;

/// "Untap target land you control. It becomes a 5/5 Elemental creature with haste. It's still a land." The land keeps the types and
/// abilities it had (CR 205.1b). The animation lasts as long as that land remains on the battlefield (no duration ends it sooner), so it
/// is indefinite; the Elemental type is a word of this card's text (CR 612.2).
fn untap_and_becomes_a_5_5_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    g.untap(land);
    g.end_sentence();
    animate(g, item.object, land, &Animation {
        power: 5,
        toughness: 5,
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
        cost("{G}{G}{G}{G}{G}"),
        untap_and_becomes_a_5_5_elemental,
        "{G}{G}{G}{G}{G}: Untap target land you control. It becomes a 5/5 Elemental creature with haste. It's still a land. (This effect lasts as long as that land remains on the battlefield.)",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::WAKEROOT_ELEMENTAL
};
