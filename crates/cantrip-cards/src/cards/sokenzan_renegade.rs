use cantrip_api::*;
use cantrip_mechanics::{bushido, cards_in_hand, players, triggers};
use cantrip_oracle as oracle;

/// The one player with more cards in hand than each other player (CR 402.1).
fn most_cards_in_hand(q: &dyn Query) -> Option<PlayerId> {
    players::with_more_than_each_other(q, |p| cards_in_hand(q, p) as i64)
}

/// The intervening "if" (CR 603.4), checked as it triggers and as it resolves.
fn a_player_has_the_most(q: &dyn Query, _: &Asker) -> bool {
    most_cards_in_hand(q).is_some()
}

/// "The player who has the most cards in hand gains control of this creature" (CR 611.2a), whoever that is by now.
fn change_sides(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(leader) = most_cards_in_hand(g) {
        g.gain_control(item.object, item.object, leader, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(triggers::YOUR_UPKEEP, change_sides,
            "At the beginning of your upkeep, if a player has more cards in hand than each other player, the player who has the most cards in hand gains control of this creature.")
            .condition(a_player_has_the_most),
    ],
    ..oracle::SOKENZAN_RENEGADE
};
