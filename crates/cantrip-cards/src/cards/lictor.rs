use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 green Tyranid Warrior creature token with trample that Lictor creates.
pub static TYRANID_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Tyranid Warrior)
};

/// "If a creature entered the battlefield under an opponent's control this turn" (CR 603.4, 603.6a): judged as each creature entered,
/// so one that has left, or that you control now, counts. It never becomes false again in the turn.
fn a_creature_entered_under_an_opponents_control(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|opponent| history::creatures_entered_under_control_this_turn(q.history(), opponent) > 0)
}

/// "Create a 3/3 green Tyranid Warrior creature token with trample" (CR 111.1).
fn create_a_tyranid_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TYRANID_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_tyranid_warrior,
        "Pheromone Trail — When this creature enters, if a creature entered the battlefield under an opponent's control this turn, create a 3/3 green Tyranid Warrior creature token with trample.",
    )
    .condition(a_creature_entered_under_an_opponents_control)],
    ..oracle::LICTOR
};

pub static EXTRA: &[&CardDef] = &[&TYRANID_WARRIOR];
