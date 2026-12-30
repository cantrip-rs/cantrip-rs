use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, lands, mana, permanents_with_subtype_you_control, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Add two mana in any combination of colors" (CR 106.1b): either mana may be any of the five colors, the same or different.
fn add_two(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), 2)
}

/// "Target land you control becomes an X/X Citizen creature with haste in addition to its other types, where X is twice the number
/// of Gates you control" (CR 613.1d, 613.4b): X is counted once, as the ability resolves (the ruling). The text names no color, so the
/// land keeps its colors. The change lasts until end of turn, and the land keeps its types and subtypes, Gate included.
fn target_land_becomes_x_x_citizen_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let x = 2 * permanents_with_subtype_you_control(g, item.controller, words.subtype(Subtype::Gate)) as i32;
    let animation = Animation {
        power: x,
        toughness: x,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[words.subtype(Subtype::Citizen)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_by(add_two).yields_any(2), "{T}: Add two mana in any combination of colors."),
        ability(TAP, target_land_becomes_x_x_citizen_with_haste, "{T}: Until end of turn, target land you control becomes an X/X Citizen creature with haste in addition to its other types, where X is twice the number of Gates you control. Activate only as a sorcery.")
            .targets(&[targets::LAND_YOU_CONTROL])
            .sorcery_speed(),
        ability(
            tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Gate) }>),
            effects::untap_self,
            "Tap an untapped Gate you control: Untap this creature.",
        ),
    ],
    ..oracle::SAGE_OF_THE_MAZE
};
