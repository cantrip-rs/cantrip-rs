use cantrip_api::*;
use cantrip_mechanics::{fight, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// Voja, Friend to Elves, the legendary 3/3 green and white Wolf creature token Tolsimir makes (CR 111.1, 205.4a).
pub static VOJA_FRIEND_TO_ELVES: CardDef = CardDef {
    name: "Voja, Friend to Elves",
    has_cost: false,
    colors: Some(ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Wolf]),
    power: Some(3),
    toughness: Some(3),
    ..CardDef::BLANK
};

/// "When Tolsimir enters, create Voja, Friend to Elves" (CR 111.4).
fn make_voja(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &VOJA_FRIEND_TO_ELVES, 1)?;
    Ok(())
}

/// "You gain 3 life and that creature fights up to one target creature you don't control" (CR 119.3, 701.14b, 608.2b): the life
/// is gained even with no target, or with the Wolf gone; a chosen target that is illegal leaves the ability unresolved.
fn gain_3_and_that_wolf_fights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 3);
    fight::that_creature_fights_first_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, make_voja, "When Tolsimir enters, create Voja, Friend to Elves, a legendary 3/3 green and white Wolf creature token."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Wolf) }>),
            gain_3_and_that_wolf_fights,
            "Whenever a Wolf you control enters, you gain 3 life and that creature fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
    ],
    ..oracle::TOLSIMIR_FRIEND_TO_WOLVES
};

pub static EXTRA: &[&CardDef] = &[&VOJA_FRIEND_TO_ELVES];
