use cantrip_api::*;
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        effects::that_player_loses_life::<3>,
        "At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they lose 3 life.",
    )
    .condition(hand::active_player_has_one_or_fewer_cards)],
    ..oracle::SHRIEKING_AFFLICTION
};
