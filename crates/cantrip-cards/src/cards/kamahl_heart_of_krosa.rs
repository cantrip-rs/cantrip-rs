use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target land you control becomes a 1/1 Elemental creature with vigilance, indestructible, and haste. It's
/// still a land." (CR 613.1d, 613.4b, 611.2a): the creature type and Elemental are added, so its other types and abilities stay
/// (the ruling); the text names no color.
fn land_becomes_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let animation = Animation {
        power: 1,
        toughness: 1,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Vigilance, Keyword::Indestructible, Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

/// Partner (CR 702.124) is a deck construction rule with nothing to do in a game.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::creatures_you_control_get_and_gain::<3, 3, { Keywords::of(&[Keyword::Trample]).0 }>,
            "At the beginning of combat on your turn, creatures you control get +3/+3 and gain trample until end of turn.",
        ),
        ability(
            cost("{1}{G}"),
            land_becomes_an_elemental,
            "{1}{G}: Until end of turn, target land you control becomes a 1/1 Elemental creature with vigilance, indestructible, and haste. It's still a land.",
        )
        .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::KAMAHL_HEART_OF_KROSA
};
