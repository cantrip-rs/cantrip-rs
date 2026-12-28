use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::a_card_is_put_into_your_graveyard),
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever a card is put into your graveyard from anywhere, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 5).and(SACRIFICE_THIS),
            library::target_player_shuffles_graveyard_into_library,
            "Remove five quest counters from this enchantment and sacrifice it: Target player shuffles their graveyard into their library.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::QUEST_FOR_ANCIENT_SECRETS
};
