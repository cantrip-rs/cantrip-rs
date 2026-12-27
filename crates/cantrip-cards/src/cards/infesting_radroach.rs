use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, triggers};
use cantrip_oracle as oracle;

/// "They get that many rad counters" (CR 510.2, 122.1i): as many as the combat damage this creature dealt that player.
fn that_player_gets_rad_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.give_rad(player, item.matched_damage_amount());
    }
    Ok(())
}

/// "Whenever an opponent mills a nonland card" (CR 701.17a, 701.17c): each such card is its own trigger.
fn an_opponent_mills_a_nonland_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (card, player) = triggers::milled_card(event)?;
    if player == me.controller || q.chars(card).is(CardType::Land) {
        return None;
    }
    Fired::about(Target::Player(player))
}

pub static CARD: CardDef = CardDef {
    // "Flying. This creature can't block." (CR 702.9, 509.1b)
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_gets_rad_counters,
            "Whenever this creature deals combat damage to a player, they get that many rad counters.",
        )
        .damage_amount(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponent_mills_a_nonland_card),
            effects::may_return_this_card_to_hand,
            "Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may return it to your hand.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        // It is about this card in the graveyard, and returns it from there (CR 113.6b, 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::INFESTING_RADROACH
};
