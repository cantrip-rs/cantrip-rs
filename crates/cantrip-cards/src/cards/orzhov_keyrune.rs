use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 1/4 white and black Thrull artifact creature with lifelink until end of turn." (CR 205.1b, 611.2a):
/// "artifact creature" keeps its card types and the Thrull replaces whatever creature types it had. The colors and the type are
/// words (CR 612).
fn awaken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 1,
        toughness: 4,
        colors: Some(words.colors(ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Black).0))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Thrull)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Lifelink]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Black]), "{T}: Add {W} or {B}."),
        ability(cost("{W}{B}"), awaken, "{W}{B}: This artifact becomes a 1/4 white and black Thrull artifact creature with lifelink until end of turn."),
    ],
    ..oracle::ORZHOV_KEYRUNE
};
