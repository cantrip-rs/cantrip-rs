use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand.
/// Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a)
fn incubation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 5, (0, 1), true, |chars| chars.is(CardType::Creature), Rest::BottomRandom)?;
    Ok(())
}

/// "Exile target creature. That creature's controller creates a 3/3 green Frog Lizard creature token." (CR 701.13, 111.1,
/// 608.2b, 608.2h): the token goes to the creature's controller read before the exile, and an illegal target stops the whole
/// spell, so nothing is created then.
fn incongruity(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(target);
    g.exile(target);
    tokens::create(g, controller, &tokens::FROG_LIZARD, 1)?;
    Ok(())
}

pub static INCUBATION: CardDef = CardDef {
    spell: spell(&[], incubation),
    ..oracle::INCUBATION
};

pub static INCONGRUITY: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], incongruity),
    ..oracle::INCONGRUITY
};

pub static CARD: CardDef = CardDef { split: Some((&INCUBATION, &INCONGRUITY)), ..oracle::INCUBATION_INCONGRUITY };

pub static EXTRA: &[&CardDef] = &[&INCUBATION, &INCONGRUITY, &tokens::FROG_LIZARD];
