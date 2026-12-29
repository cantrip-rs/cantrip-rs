use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target opponent discards a card for each Zubera that died this turn." (CR 603.10a, 700.4, 701.9b): every
/// Zubera put into a graveyard from the battlefield this turn, this one included, whoever controlled it, as it last existed there.
/// "Zubera" alone is any permanent of the type (CR 109.2), so a kindred artifact with changeling (Firdoch Core) counts though it is no
/// creature. The word is read through this card's text (CR 612.2), and the count from the history as the trigger resolves, as
/// Silent-Chant Zubera counts.
fn target_opponent_discards_for_each_zubera(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let zubera = g.words(item.object).subtype(Subtype::Zubera);
    let zuberas = g
        .history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn())
        .filter(|r| matches!(r.event, Event::ZoneChange { old, .. } if g.state().last_known(old).is_some_and(|l| l.subtypes.has(zubera))))
        .count();
    discard_chosen(g, opponent, item.object, count_u32(zuberas))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        target_opponent_discards_for_each_zubera,
        "When this creature dies, target opponent discards a card for each Zubera that died this turn.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ASHEN_SKIN_ZUBERA
};
