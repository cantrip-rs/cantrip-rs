use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, tokens};
use cantrip_oracle as oracle;

const MAY_CHOOSE_A_PLAYER: Question = Question::new(
    "ChoosePlayer",
    "choose a player?",
    "That player returns a creature they control to its owner's hand",
    "Choose a player",
    "Don't choose",
);

/// "If X is 2, you may choose a player. They return a creature they control to its owner's hand." The spell's controller may choose
/// nobody. The chosen player picks the creature among those they control (CR 608.2d); with no creature, nothing returns.
fn choose_a_player_returns_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CHOOSE_A_PLAYER))? {
        return Ok(());
    }
    let players: Vec<PlayerId> = g.state().seats().filter(|&p| g.state().in_game(p)).collect();
    if let Some(chosen) = choose::player(g, item.controller, item.object, players, "returns a creature they control", 0)? {
        let creatures: Vec<ObjectId> = g.permanents_of(chosen).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let picked = choose::select(g, chosen, item.object, Purpose::ReturnToHand, creatures, select::cards(select::exactly(1)))?;
        if let Some(&creature) = picked.first() {
            g.return_to_hand(&[creature]);
        }
    }
    Ok(())
}

/// "If X is 3, create a 4/4 blue and red Elemental creature token." (CR 111.1)
fn create_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_4_4_BLUE_RED, 1)?;
    Ok(())
}

/// The three modes by X (CR 107.3a, 601.2b): X 1, X 2 and X 3 each do their own mode, and X 4 or more does all of them.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match item.x {
        1 => effects::scry_then_draw::<1>(g, item)?,
        2 => choose_a_player_returns_a_creature(g, item)?,
        3 => create_an_elemental(g, item)?,
        x if x >= 4 => {
            effects::scry_then_draw::<1>(g, item)?;
            choose_a_player_returns_a_creature(g, item)?;
            create_an_elemental(g, item)?;
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::MULTIPLE_CHOICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED];
