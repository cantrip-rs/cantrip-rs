use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "If that player controls more creatures than you" (CR 603.4): "that player" is the one whose end step it is, the active
/// player, both as the ability would trigger and as it resolves in that step.
fn that_player_controls_more_creatures(q: &dyn Query, asker: &Asker) -> bool {
    let creatures = |p| q.permanents_of(p).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count();
    creatures(q.state().turn.active) > creatures(asker.controller)
}

/// "If that player controls more lands than you" (CR 603.4).
fn that_player_controls_more_lands(q: &dyn Query, asker: &Asker) -> bool {
    lands_you_control(q, q.state().turn.active) > lands_you_control(q, asker.controller)
}

fn create_a_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 1)?;
    Ok(())
}

const ASK: Question = Question::new("SearchLibrary", "search your library for a basic Plains card?", "Put it onto the battlefield tapped, then shuffle", "Search", "Don't search");

/// "You may search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 701.24a).
fn may_fetch_a_basic_plains_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, select::BASIC_PLAINS_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_END_STEP,
            create_a_soldier,
            "At the beginning of each opponent's end step, if that player controls more creatures than you, create a 1/1 white Soldier creature token.",
        )
        .condition(that_player_controls_more_creatures),
        triggered(
            triggers::EACH_OPPONENTS_END_STEP,
            may_fetch_a_basic_plains_tapped,
            "At the beginning of each opponent's end step, if that player controls more lands than you, you may search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.",
        )
        .condition(that_player_controls_more_lands),
    ],
    ..oracle::KEEPER_OF_THE_ACCORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
