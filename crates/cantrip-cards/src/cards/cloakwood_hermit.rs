use cantrip_api::*;
use cantrip_mechanics::{history, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "If a creature card was put into your graveyard from anywhere this turn" (CR 603.4): asked as the end step begins and again
/// as the ability resolves. A token is no card (CR 108.2b).
fn a_creature_card_was_put_into_your_graveyard(q: &dyn Query, me: &Asker) -> bool {
    history::creature_cards_put_into_graveyards_this_turn(q, Some(me.controller)) >= 1
}

fn create_two_tapped_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::SQUIRREL, 2)?;
    Ok(())
}

/// The ability is each commander's own, so "you" and "your" in it are the commander's controller's.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::YOUR_END_STEP,
        create_two_tapped_squirrels,
        "At the beginning of your end step, if a creature card was put into your graveyard from anywhere this turn, create two tapped 1/1 green Squirrel creature tokens.",
    )
    .condition(a_creature_card_was_put_into_your_graveyard)],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"At the beginning of your end step, if a creature card was put into your graveyard from anywhere this turn, create two tapped 1/1 green Squirrel creature tokens.\"",
    )],
    ..oracle::CLOAKWOOD_HERMIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
