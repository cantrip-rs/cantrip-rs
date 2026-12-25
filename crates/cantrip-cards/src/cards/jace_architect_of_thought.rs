use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library, weaken_attackers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls attacks" (CR 508.1m, 603.2c): one trigger for each, whichever player or planeswalker it
/// attacks (the ruling), "opponent" being one of the player who made the ability (CR 603.7e).
fn an_opponents_creature_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) != me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "+1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn." (CR 603.7).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    weaken_attackers::until_your_next_turn(g, item, &CARD);
    Ok(())
}

/// "-2: Reveal the top three cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and
/// the other on the bottom of your library in any order." (CR 701.20a, 700.3, 608.2c-d, 401.4): you choose which pile is which and the
/// order of the other; either pile may be empty (the rulings).
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 3);
    g.reveal(you, &revealed);
    let (hand, rest) = choose::an_opponent_separates_you_choose(g, item, revealed)?;
    g.return_to_hand_revealed(&hand);
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &order);
    Ok(())
}

/// "-8: For each player, search that player's library for a nonland card and exile it, then that player shuffles. You may cast those
/// cards without paying their mana costs." (CR 701.23a-b, 608.2g, 118.9): the players in turn order, you included, every card
/// exiled before any is cast (the ruling); you may fail to find one. Then you cast any of them, one at a time in any order; one
/// not cast stays exiled.
fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut exiled: Vec<ObjectId> = Vec::new();
    for player in everyone {
        let found = library::search(g, you, player, item.object, SearchDestination::Exile, select::NONLAND_CARD)?;
        exiled.extend(g.exile_all(&found));
        g.shuffle(player);
    }
    let exiled = library::still_exiled(g, &exiled);
    choose::cast_any_number_free(g, you, item.object, &exiled)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            plus_one,
            "+1: Until your next turn, whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn.",
        ),
        ability(
            loyalty(-2),
            minus_two,
            "\u{2212}2: Reveal the top three cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other on the bottom of your library in any order.",
        ),
        ability(
            loyalty(-8),
            minus_eight,
            "\u{2212}8: For each player, search that player's library for a nonland card and exile it, then that player shuffles. You may cast those cards without paying their mana costs.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, an_opponents_creature_attacks),
        weaken_attackers::attacker_weakens::<1>,
        "Whenever a creature an opponent controls attacks, it gets -1/-0 until end of turn.",
    )],
    ..oracle::JACE_ARCHITECT_OF_THOUGHT
};
