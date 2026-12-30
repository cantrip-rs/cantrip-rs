use cantrip_api::*;
use cantrip_mechanics::{animate, effects, statics, targets, triggers, Animation};
use cantrip_oracle as oracle;

/// The text's "you may" (CR 603.5), asked as the trigger resolves.
const ANIMATE_LAND: Question = Question::new(
    "AnimateLand",
    "have target land you control become a 3/3 Elemental creature with haste until end of turn?",
    "",
    "Animate",
    "Don't",
);

/// "You may have target land you control become a 3/3 Elemental creature with haste until end of turn. It's still a land." (CR
/// 611.2a, 613.1d): it keeps the types, subtypes and colors it has (CR 205.1b). Nothing is asked if the target is no longer legal
/// (CR 608.2b).
fn you_may_animate_target_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ANIMATE_LAND))? {
        return Ok(());
    }
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_land_creatures,
        statics::have_vigilance,
        "Land creatures you control have vigilance.",
    )],
    abilities: &[triggered(
        triggers::LANDFALL,
        you_may_animate_target_land,
        "Landfall \u{2014} Whenever a land you control enters, you may have target land you control become a 3/3 Elemental creature with haste until end of turn. It's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::EMBODIMENT_OF_INSIGHT
};
