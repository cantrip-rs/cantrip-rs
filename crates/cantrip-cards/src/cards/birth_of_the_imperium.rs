use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, tokens};
use cantrip_oracle as oracle;

/// The 2/2 white Astartes Warrior creature token with vigilance (CR 111.4): made by chapter I, one for each opponent. No other
/// implemented card prints it, so it lives here.
pub static ASTARTES_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    text: "Vigilance",
    ..token!(Astartes Warrior)
};

/// I: "Create a 2/2 white Astartes Warrior creature token with vigilance for each opponent you have." (CR 111.1, 701.7): the
/// opponents are counted as the chapter resolves, and all the tokens are made at once, as one event.
fn create_an_astartes_warrior_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &ASTARTES_WARRIOR, opponents)?;
    Ok(())
}

/// III: "Draw two cards for each opponent who controls fewer creatures than you." (CR 121.1, 608.2h): each side's creatures are
/// counted as the chapter resolves, the controller's among yours, and two cards are drawn for each opponent with fewer.
fn draw_two_for_each_opponent_who_controls_fewer_creatures_than_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours = creatures_you_control(g, item.controller);
    let fewer = g.state().opponents(item.controller).filter(|&opponent| creatures_you_control(g, opponent) < yours).count();
    g.draw(item.controller, 2 * fewer as u32);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&ASTARTES_WARRIOR];

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            create_an_astartes_warrior_for_each_opponent,
            "I \u{2014} Create a 2/2 white Astartes Warrior creature token with vigilance for each opponent you have.",
        ),
        chapter(2, effects::each_opponent_sacrifices_creatures::<1>, "II \u{2014} Each opponent sacrifices a creature of their choice."),
        chapter(
            3,
            draw_two_for_each_opponent_who_controls_fewer_creatures_than_you,
            "III \u{2014} Draw two cards for each opponent who controls fewer creatures than you.",
        ),
    ],
    ..oracle::BIRTH_OF_THE_IMPERIUM
};
