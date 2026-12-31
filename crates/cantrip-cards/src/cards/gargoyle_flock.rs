use cantrip_api::*;
use cantrip_mechanics::history::creatures_entered_under_control_this_turn;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Tyranid Gargoyle creature token with flying (CR 111.4, 702.9). Gargoyle Flock makes it.
pub static GARGOYLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Tyranid Gargoyle)
};

/// "If a creature entered the battlefield under your control this turn" (CR 603.4): an intervening "if", asked as the end step begins
/// and again as the ability resolves. Your own creatures count, this one included; an opponent's creature entering does not.
fn a_creature_entered_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    creatures_entered_under_control_this_turn(q.history(), asker.controller) > 0
}

fn create_a_gargoyle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GARGOYLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_gargoyle,
        "Skyswarm \u{2014} At the beginning of your end step, if a creature entered the battlefield under your control this turn, create a 1/1 blue Tyranid Gargoyle creature token with flying.",
    )
    .condition(a_creature_entered_under_your_control_this_turn)],
    ..oracle::GARGOYLE_FLOCK
};

pub static EXTRA: &[&CardDef] = &[&GARGOYLE];
