use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Remove three quest counters from this enchantment and sacrifice it: Return up to two target creature cards from your
/// graveyard to your hand." (CR 602.2b, 701.21a): the counters and the sacrifice are the cost, paid on activation; the targets
/// are chosen then too (CR 601.2c), and a target that has left the graveyard by resolution is simply not returned (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Landfall \u{2014} Whenever a land you control enters, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 3).and(SACRIFICE_THIS),
            effects::return_each_target_to_hand,
            "Remove three quest counters from this enchantment and sacrifice it: Return up to two target creature cards from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)]),
    ],
    ..oracle::SOUL_STAIR_EXPEDITION
};
