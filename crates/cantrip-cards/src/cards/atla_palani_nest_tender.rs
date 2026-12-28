use cantrip_api::*;
use cantrip_mechanics::{library, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/1 green Egg creature token with defender (CR 111.3, 111.4).
pub static EGG: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Defender]),
    ..token!(Egg)
};

fn create_an_egg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &EGG, 1)?;
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on
/// the bottom of your library in a random order." (CR 701.20a, 401.4): with no creature card the whole library is revealed and
/// put back in a random order (the ruling).
fn reveal_until_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (creature, others) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature));
    if let Some(card) = creature {
        g.put_onto_battlefield(card, you, false)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}").and(TAP), create_an_egg, "{2}, {T}: Create a 0/1 green Egg creature token with defender."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Egg) }>),
            reveal_until_a_creature,
            "Whenever an Egg you control dies, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::ATLA_PALANI_NEST_TENDER
};

pub static EXTRA: &[&CardDef] = &[&EGG];
