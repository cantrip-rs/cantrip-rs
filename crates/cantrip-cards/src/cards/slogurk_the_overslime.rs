use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            effects::plus_one_counter_on_this,
            "Whenever a land card is put into your graveyard from anywhere, put a +1/+1 counter on Slogurk.",
        ),
        ability(
            remove_counters(CounterKind::PlusOne, 3),
            effects::return_this_to_hand,
            "Remove three +1/+1 counters from Slogurk: Return it to its owner's hand.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_each_target_to_hand,
            "When Slogurk leaves the battlefield, return up to three target land cards from your graveyard to your hand.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 3)]),
    ],
    ..oracle::SLOGURK_THE_OVERSLIME
};
