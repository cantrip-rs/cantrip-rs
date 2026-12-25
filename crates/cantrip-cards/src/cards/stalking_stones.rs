use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This land becomes a 3/3 Elemental artifact creature that's still a land. (This effect lasts indefinitely.)" (CR 205.1b, 611.2a):
/// the land gains the types and is a 3/3 with no duration, for as long as it is this object (CR 400.7). It names no color, so it
/// stays colorless. Each activation is a new effect of the same values, the later one setting power and toughness (CR 613.7).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = g.words(item.object).subtype(Subtype::Elemental);
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[subtype],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{6}"), becomes_creature, "{6}: This land becomes a 3/3 Elemental artifact creature that's still a land. (This effect lasts indefinitely.)"),
    ],
    ..oracle::STALKING_STONES
};
