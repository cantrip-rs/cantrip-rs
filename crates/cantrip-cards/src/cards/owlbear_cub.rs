use cantrip_api::*;
use cantrip_mechanics::library::rest_to_bottom_in_random_order;
use cantrip_mechanics::{choose, lands_you_control, select, top_of_library};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks a player who controls eight or more lands" (CR 508.1m, 603.2): a player, never a
/// planeswalker or battle (CR 508.1b), with eight lands as it is declared. That player is the subject.
fn attacks_a_player_with_eight_lands(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *attacker == me.source && lands_you_control(q, *p) >= 8 => {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "Look at the top eight cards of your library. You may put a creature card from among them onto the battlefield tapped and
/// attacking that player. Put the rest on the bottom of your library in a random order." (CR 401.4, 508.4, 608.2c)
fn put_a_creature_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 8);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), select::CREATURE_CARD)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_attacking(card, you, item.subject, &[])?;
    }
    rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, attacks_a_player_with_eight_lands),
        put_a_creature_attacking,
        "Mama's Coming \u{2014} Whenever this creature attacks a player who controls eight or more lands, look at the top eight cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking that player. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::OWLBEAR_CUB
};
