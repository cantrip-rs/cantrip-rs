use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 3/3 Dinosaur artifact creature until end of turn." (CR 205.1b, 611.2a, 613.1d): the artifact keeps its
/// card type and the Dinosaur, a word of the text (CR 612), replaces whatever creature types it had. The text names no color, so
/// the colors stay as they are.
fn becomes_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Dinosaur)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{3}"), becomes_dinosaur, "{3}: This artifact becomes a 3/3 Dinosaur artifact creature until end of turn."),
    ],
    ..oracle::FOUNTAIN_OF_ICHOR
};
