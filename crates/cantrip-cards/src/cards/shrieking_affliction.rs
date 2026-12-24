use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If that player has one or fewer cards in hand" (CR 603.4): the player whose upkeep it is, checked as the step begins and
/// again as the ability resolves.
fn active_player_has_one_or_fewer_cards(q: &dyn Query, _: &Asker) -> bool {
    q.state().zone(Zone::hand(q.state().turn.active)).len() <= 1
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        effects::that_player_loses_life::<3>,
        "At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 3 life.",
    )
    .condition(active_player_has_one_or_fewer_cards)],
    ..oracle::SHRIEKING_AFFLICTION
};
