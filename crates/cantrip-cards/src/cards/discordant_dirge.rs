use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Look at target opponent's hand and choose up to X cards from it, where X is the number of verse counters on this enchantment.
/// That player discards those cards" (CR 608.2d, 701.9a): X is read as the enchantment last existed (CR 608.2h), and the cards
/// are discarded together.
fn choose_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    hand::look_at_hand_and_discard_chosen(g, item, player, select::cards(select::up_to(verses)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            cost("{B}").and(SACRIFICE_THIS),
            choose_discards,
            "{B}, Sacrifice this enchantment: Look at target opponent's hand and choose up to X cards from it, where X is the number of verse counters on this enchantment. That player discards those cards.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::DISCORDANT_DIRGE
};
