use cantrip_api::*;
use cantrip_mechanics::{animate, Animation};
use cantrip_oracle as oracle;

/// "Threshold — {G}{W}: This land becomes a 4/4 green and white Insect Monk creature with first strike until end of turn. It's still
/// a land. Activate only if there are seven or more cards in your graveyard." (CR 613.1d, 613.1e, 613.4b, 611.2a): the land keeps its
/// land type and gets the creature type and colors as an effect until the end of the turn.
fn becomes_insect_monk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 4,
        toughness: 4,
        colors: Some(ColorSet::of(words.color(Color::Green)).with(words.color(Color::White))),
        types: TypeSet::NONE,
        subtypes: &[words.subtype(Subtype::Insect), words.subtype(Subtype::Monk)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::FirstStrike]),
        ability: None,
    };
    animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{G}{W}"),
            becomes_insect_monk,
            "Threshold \u{2014} {G}{W}: This land becomes a 4/4 green and white Insect Monk creature with first strike until end of turn. It's still a land. Activate only if there are seven or more cards in your graveyard.",
        )
        .condition(cantrip_mechanics::you_have_threshold),
    ],
    ..oracle::NANTUKO_MONASTERY
};
