use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you attack enchanted player" (CR 508.3e): once for a declaration with one or more of your creatures attacking that
/// player, not their planeswalkers or battles. "That player" is the subject.
fn you_attack_the_enchanted_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let them = q.obj(me.source).attached_player?;
    let attacking = q.state().attackers.iter().any(|a| a.target == Target::Player(them) && q.controller(a.id) == me.controller);
    attacking.then_some(()).and(Fired::about(Target::Player(them)))
}

/// "That player loses 2 life. You draw a card and gain 2 life."
fn drain_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_loses_life::<2>(g, item)?;
    g.end_sentence();
    effects::draw_a_card_and_gain_life::<2>(g, item)
}

/// "Whenever a player attacks you" (CR 508.3e): creatures attacking you, not your planeswalkers or battles. The attacking
/// player is the subject.
fn a_player_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { player, .. } = event else { return None };
    let at_you = q.state().attackers.iter().any(|a| a.target == Target::Player(me.controller));
    at_you.then_some(()).and(Fired::about(Target::Player(*player)))
}

/// "You may attach this Aura to that player." (CR 701.3a): asked only while the Aura is there to move.
fn may_attach_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(them) = item.subject else { return Ok(()) };
    if is_live(g, item.object) && g.is_on_battlefield(item.object) && effects::ask_may(g, item.controller, item.object, Purpose::Attach)? {
        g.attach_to_player(item.object, them);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::OPPONENT),
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, you_attack_the_enchanted_player),
            drain_them,
            "Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain 2 life.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, a_player_attacks_you),
            may_attach_to_that_player,
            "Whenever a player attacks you, you may attach this Aura to that player.",
        ),
    ],
    ..oracle::ARCHNEMESIS
};
