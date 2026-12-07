use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Whenever another player attacks with two or more creatures" (CR 508.1, 603.2): one trigger for the declaration of attackers
/// by a player other than this ability's controller, the ability being about that player (`Fired::about`) - "they". The count
/// is the creatures declared together, so a creature put onto the battlefield attacking afterwards (CR 508.4) is not in it.
fn another_player_attacks_with_two_or_more(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count } if *player != me.controller && *count >= 2 => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "They draw a card if none of those creatures attacked you" (CR 508.1, 608.2c): of the creatures declared in this combat, none
/// was declared as attacking this ability's controller. An attacked planeswalker or battle does not make it "you" (the rulings),
/// and what has happened to the creatures since the declaration does not matter: the declaration is in the history.
fn draw_if_none_attacked_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let attacked_you = history::this_combat(g)
        .iter()
        .any(|r| matches!(r.event, Event::Attacks { defender: Target::Player(p), .. } if p == item.controller));
    if !attacked_you {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
            |g, item| effects::draw(g, item, 1),
            "Whenever you attack with two or more creatures, draw a card.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, another_player_attacks_with_two_or_more),
            draw_if_none_attacked_you,
            "Whenever another player attacks with two or more creatures, they draw a card if none of those creatures attacked you.",
        ),
    ],
    ..oracle::FIREMANE_COMMANDO
};
