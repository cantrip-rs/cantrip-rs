use cantrip_api::*;
use cantrip_mechanics::{choose, tokens, triggers};
use cantrip_oracle as oracle;

const DELAYED_TEXT: &str = "At the beginning of that player's next end step, you draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens.";

/// "Choose an opponent. At the beginning of that player's next end step, ..." (CR 603.7, 608.2d): chosen as this resolves and
/// not targeted; the delayed ability waits for that player's own end step and is about them.
fn choose_an_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let Some(opponent) = choose::player(g, item.controller, item.object, opponents, "is watched for attacking you", 0)? else { return Ok(()) };
    let when = DelayedWhen::Step { step: Step::End, on_turn_of: Some(opponent) };
    g.delayed_trigger(when, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Player(opponent));
    Ok(())
}

/// "You draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens." (CR
/// 508.1, 508.4, 608.2h): a creature declared as an attacker of you, not of a planeswalker or battle of yours (the ruling). The
/// turn is theirs, so every attack declared in it is theirs.
fn draw_or_create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let attacked = g.history().this_turn().iter().any(|r| matches!(r.event, Event::Attacks { defender: Target::Player(player), .. } if player == you));
    if attacked {
        tokens::create(g, you, &tokens::HUMAN_SOLDIER, 3)?;
    } else {
        g.draw(you, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        choose_an_opponent,
        "At the beginning of your end step, choose an opponent. At the beginning of that player's next end step, you draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens.",
    )],
    delayed: &[delayed_trigger(draw_or_create_soldiers, DELAYED_TEXT)],
    ..oracle::FARAMIR_PRINCE_OF_ITHILIEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
