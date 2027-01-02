use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 2/3 green and blue Crab artifact creature with hexproof until end of turn." (CR 205.1b, 611.2a): "artifact
/// creature" keeps its card types and the Crab replaces whatever creature types it had. The colors and the type are words (CR 612).
fn awaken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 2,
        toughness: 3,
        colors: Some(words.colors(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::Blue).0))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Crab)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Hexproof]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}."),
        ability(
            cost("{G}{U}"),
            awaken,
            "{G}{U}: This artifact becomes a 2/3 green and blue Crab artifact creature with hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)",
        ),
    ],
    ..oracle::SIMIC_KEYRUNE
};
