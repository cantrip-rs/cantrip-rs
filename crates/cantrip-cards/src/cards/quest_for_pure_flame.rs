use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "Remove four quest counters from this enchantment and sacrifice it: If any source you control would deal damage to a
/// permanent or player this turn, it deals double that damage to that permanent or player instead" (CR 611.2a, 614.1): the
/// cost, four counters and the sacrifice, was paid on activation, so the enchantment is already in its owner's graveyard.
/// The replacement lasts until the turn ends, made by this ability for its controller, not by the enchantment (CR 608.2c).
fn double_damage_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(
        item.controller,
        item.object,
        EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::source_you_control_deals_damage_to_an_opponent),
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever a source you control deals damage to an opponent, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 4).and(SACRIFICE_THIS),
            double_damage_this_turn,
            "Remove four quest counters from this enchantment and sacrifice it: If any source you control would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        replacements::damage_from_a_source_you_control,
        replacements::it_deals_double_that_damage,
        "deals double that damage instead",
    )
    .text("If any source you control would deal damage to a permanent or player this turn, it deals double that damage to that permanent or player instead.")],
    ..oracle::QUEST_FOR_PURE_FLAME
};
