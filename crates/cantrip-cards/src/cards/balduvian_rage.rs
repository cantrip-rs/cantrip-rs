use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Target attacking creature gets +X/+0 until end of turn. Draw a card at the beginning of the next turn's upkeep." (CR 107.3a,
/// 603.7): a spell whose only target is illegal does not resolve, so no card is drawn (CR 608.2b).
fn pump_then_draw_at_the_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_x_times::<1, 0>(g, item)?;
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], pump_then_draw_at_the_next_upkeep),
    delayed: &[delayed_trigger(effects::draw_a_card, "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::BALDUVIAN_RAGE
};
