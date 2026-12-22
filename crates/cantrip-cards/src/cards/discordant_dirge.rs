use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Look at target opponent's hand and choose up to X cards from it, where X is the number of verse counters on this enchantment.
/// That player discards those cards" (CR 608.2d, 701.9a): X is read as the enchantment last existed (CR 608.2h), and the cards
/// are discarded together.
fn choose_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.look_at(item.controller, &hand);
    let chosen = choose::select(g, item.controller, item.object, Purpose::TakeFromHand, hand, select::cards(select::up_to(verses)))?;
    g.discard_together(&chosen);
    Ok(())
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
