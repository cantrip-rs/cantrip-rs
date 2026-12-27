use cantrip_api::*;
use cantrip_mechanics::{crew::crew, lands_you_control, library, select};
use cantrip_oracle as oracle;

/// "If defending player controls more lands than you" (CR 603.4, 109.4).
fn controls_more_lands(q: &dyn Query, defending: PlayerId, you: PlayerId) -> bool {
    lands_you_control(q, defending) > lands_you_control(q, you)
}

/// "Whenever this Vehicle attacks, if defending player controls more lands than you" (CR 508.5, 603.4): the player this attack is
/// against, or whose planeswalker it is; the ability is about that player.
fn this_attacks_a_player_with_more_lands(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defending, .. } if *attacker == me.source && controls_more_lands(q, *defending, me.controller) => {
            Fired::about(Target::Player(*defending))
        }
        _ => None,
    }
}

/// "Search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 701.23b), after
/// the intervening "if" is checked again (CR 603.4).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = item.subject.player() else { return Ok(()) };
    if !controls_more_lands(g, defending, item.controller) {
        return Ok(());
    }
    library::find_to_battlefield(g, item.controller, item.object, select::BASIC_PLAINS_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, this_attacks_a_player_with_more_lands),
            search,
            "Whenever this Vehicle attacks, if defending player controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.",
        ),
        crew(2, "Crew 2"),
    ],
    ..oracle::AERIAL_SURVEYOR
};
