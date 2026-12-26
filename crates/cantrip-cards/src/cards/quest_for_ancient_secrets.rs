use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player shuffles their graveyard into their library" (CR 701.24a). The cost, five counters and the sacrifice,
/// was paid on activation, so the enchantment itself is in its owner's graveyard and is shuffled in when it is the target
/// player's. Nothing happens for a target that is no longer legal (CR 608.2b).
fn shuffle_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        library::shuffle_graveyard_into_library(g, player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::a_card_is_put_into_your_graveyard),
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever a card is put into your graveyard from anywhere, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 5).and(SACRIFICE_THIS),
            shuffle_graveyard,
            "Remove five quest counters from this enchantment and sacrifice it: Target player shuffles their graveyard into their library.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::QUEST_FOR_ANCIENT_SECRETS
};
