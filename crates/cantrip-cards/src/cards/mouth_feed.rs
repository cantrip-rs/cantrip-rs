use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 3/3 green Hippo creature token Mouth makes.
pub static HIPPO: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Hippo)
};

/// "Create a 3/3 green Hippo creature token." (CR 111.1, 701.7a).
fn mouth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HIPPO, 1)?;
    Ok(())
}

pub static MOUTH: CardDef = CardDef { spell: spell(&[], mouth), ..oracle::MOUTH };

/// "Draw a card for each creature you control with power 3 or greater." The creatures are counted once, as Feed resolves
/// (CR 608.2h).
fn feed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let big = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && c.power.is_some_and(|power| power >= 3)
        })
        .count();
    g.draw(item.controller, big as u32);
    Ok(())
}

pub static FEED: CardDef = CardDef { spell: spell(&[], feed), ..oracle::FEED };

pub static CARD: CardDef = CardDef { split: Some((&MOUTH, &FEED)), ..oracle::MOUTH_FEED };

pub static EXTRA: &[&CardDef] = &[&MOUTH, &FEED, &HIPPO];
