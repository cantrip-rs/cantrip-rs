use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature dies, draw a card for each Zubera that died this turn." (CR 121.1, 603.10a, 700.4): every Zubera put into a
/// graveyard from the battlefield this turn, this one included, whoever controlled it, as it last existed there. "Zubera" alone is any
/// permanent of the type (CR 109.2), so a kindred artifact with changeling (Firdoch Core) counts though it is no creature. Read from the
/// history as the trigger resolves.
fn draw_a_card_for_each_zubera_that_died_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zubera = g.words(item.object).subtype(Subtype::Zubera);
    let zuberas = g
        .history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn())
        .filter(|r| matches!(r.event, Event::ZoneChange { old, .. } if g.state().last_known(old).is_some_and(|l| l.subtypes.has(zubera))))
        .count();
    g.draw(item.controller, zuberas as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        draw_a_card_for_each_zubera_that_died_this_turn,
        "When this creature dies, draw a card for each Zubera that died this turn.",
    )],
    ..oracle::FLOATING_DREAM_ZUBERA
};
