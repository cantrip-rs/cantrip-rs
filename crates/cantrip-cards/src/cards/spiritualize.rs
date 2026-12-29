use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, whenever target creature deals damage, you gain that much life. Draw a card." (CR 611.2a, 603.7b): the
/// delayed ability watches the target creature for this turn, as Paladin of Prahv's forecast does, and the card is drawn after
/// it is set up. With its one target gone the spell does not resolve, so nothing is watched and no card is drawn (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn_watching_target_0(g, item)?;
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    delayed: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_matched_damage_life,
        "Whenever target creature deals damage, you gain that much life.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::SPIRITUALIZE
};
