use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 4/4 red and green Dragon artifact creature with flying until end of turn." (CR 205.1b, 611.2a): the
/// artifact keeps its card types and the Dragon replaces whatever creature types it had. The colors and the type are words (CR 612).
fn becomes_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: Some(words.colors(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Dragon)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Flying]),
        ability: None,
    };
    g.one_instruction(&mut |g| {
        animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        ability(cost("{4}{R}{G}"), becomes_dragon, "{4}{R}{G}: This artifact becomes a 4/4 red and green Dragon artifact creature with flying until end of turn."),
    ],
    ..oracle::ATARKA_MONUMENT
};
