use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 2/2 white and blue Bird artifact creature with flying until end of turn." (CR 205.1b, 611.2a): the
/// artifact keeps its card types and the Bird replaces whatever creature types it had. The colors and the type are words (CR 612).
fn becomes_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 2,
        toughness: 2,
        colors: Some(words.colors(ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Blue).0))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Bird)],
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
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}."),
        ability(cost("{W}{U}"), becomes_bird, "{W}{U}: This artifact becomes a 2/2 white and blue Bird artifact creature with flying until end of turn."),
    ],
    ..oracle::AZORIUS_KEYRUNE
};
