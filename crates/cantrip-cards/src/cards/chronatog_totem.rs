use cantrip_api::*;
use cantrip_mechanics::{Animation, effects};
use cantrip_oracle as oracle;

/// "This artifact becomes a 1/2 blue Atog artifact creature until end of turn" (CR 205.1b, 613.4b): its color becomes blue, and Atog replaces
/// any creature types it had. "Blue" and "Atog" are words of its text (CR 612).
fn animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let animation = Animation {
        power: 1,
        toughness: 2,
        colors: Some(ColorSet::of(words.color(Color::Blue))),
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[words.subtype(Subtype::Atog)],
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::NONE,
        ability: None,
    };
    cantrip_mechanics::animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{1}{U}"), animate, "{1}{U}: This artifact becomes a 1/2 blue Atog artifact creature until end of turn."),
        ability(
            cost("{0}"),
            effects::this_gets_three_and_you_skip_your_next_turn,
            "{0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn and only if this permanent is a creature.",
        )
        .once_each_turn()
        .condition(effects::this_is_a_creature),
    ],
    ..oracle::CHRONATOG_TOTEM
};
