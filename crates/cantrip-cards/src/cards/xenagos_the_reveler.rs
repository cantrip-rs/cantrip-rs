use cantrip_api::*;
use cantrip_mechanics::select::{ANY_NUMBER, CREATURE_OR_LAND};
use cantrip_mechanics::{choose, choose_colors, creatures_you_control, tokens, top_of_library};
use cantrip_oracle as oracle;

/// The 2/2 red and green Satyr creature token with haste (CR 111.4).
pub static HASTY_SATYR: CardDef = CardDef {
    // Red (bit 3) and green (bit 4).
    colors: Some(ColorSet(0b11000)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Haste]),
    ..token!(Satyr)
};

/// "Add X mana in any combination of {R} and/or {G}, where X is the number of creatures you control." (CR 606.3, 608.2h): no
/// mana ability, so it uses the stack; X is counted and each mana's color chosen as it resolves (the ruling).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = creatures_you_control(g, you) as u32;
    if x == 0 {
        return Ok(());
    }
    let red_or_green = ColorSet(0b11000);
    for color in choose_colors(g, you, item.object, red_or_green, x)? {
        g.add_mana(you, color.mana(), 1);
    }
    Ok(())
}

/// "Exile the top seven cards of your library. You may put any number of creature and/or land cards from among them onto the
/// battlefield." (CR 608.2c, 110.2a): those chosen enter together, and the rest stay exiled.
fn minus_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 7);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    let rule = Selection::of(ANY_NUMBER, &[CREATURE_OR_LAND]).called("creature or land");
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, exiled, rule)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Add X mana in any combination of {R} and/or {G}, where X is the number of creatures you control."),
        ability(
            loyalty(0),
            |g, item| {
                tokens::create(g, item.controller, &HASTY_SATYR, 1)?;
                Ok(())
            },
            "0: Create a 2/2 red and green Satyr creature token with haste.",
        ),
        ability(
            loyalty(-6),
            minus_six,
            "\u{2212}6: Exile the top seven cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield.",
        ),
    ],
    ..oracle::XENAGOS_THE_REVELER
};

pub static EXTRA: &[&CardDef] = &[&HASTY_SATYR];
