use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, protection, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{B}{B}")),
    statics: &[protection::from::<{ Color::White as u8 }>("Protection from white")],
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_DISCARDS,
            effects::plus_one_counter_on_this,
            "Whenever an opponent discards a card, put a +1/+1 counter on Tourach.",
        ),
        triggered(
            triggers::THIS_ENTERS,
            effects::target_player_discards_at_random::<2>,
            "When Tourach enters, if it was kicked, target opponent discards two cards at random.",
        )
        .targets(&[targets::OPPONENT])
        .condition(kicker::was_kicked),
    ],
    ..oracle::TOURACH_DREAD_CANTOR
};
