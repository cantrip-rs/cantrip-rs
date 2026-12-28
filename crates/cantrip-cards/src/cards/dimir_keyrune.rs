use cantrip_api::*;
use cantrip_mechanics::{animate, effects, Animation};
use cantrip_oracle as oracle;

/// "This artifact becomes a 2/2 blue and black Horror artifact creature until end of turn and can't be blocked this turn." (CR
/// 205.1b, 611.2a, 509.1b): "artifact creature" keeps its card types and the Horror replaces whatever creature types it had. The
/// "can't be blocked" is on the object for the turn, creature or not. The colors and the type are words (CR 612).
fn awaken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 2,
        toughness: 2,
        colors: Some(words.colors(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Horror)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    g.one_instruction(&mut |g| {
        animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
        effects::this_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black]), "{T}: Add {U} or {B}."),
        ability(cost("{U}{B}"), awaken, "{U}{B}: This artifact becomes a 2/2 blue and black Horror artifact creature until end of turn and can't be blocked this turn."),
    ],
    ..oracle::DIMIR_KEYRUNE
};
