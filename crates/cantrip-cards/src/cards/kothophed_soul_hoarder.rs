use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a permanent owned by another player is put into a graveyard from the battlefield" (CR 700.4, 603.10a): the permanent as
/// it last was on the battlefield, which is the trigger's subject. What matters is its owner (CR 108.3), not its controller: one
/// Kothophed's controller owns does not trigger, whoever controlled it, and one an opponent owns does, whoever controlled it.
fn owned_by_another_player_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.obj(*old).owner != me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, owned_by_another_player_dies),
        effects::draw_a_card_and_lose_1_life,
        "Whenever a permanent owned by another player is put into a graveyard from the battlefield, you draw a card and you lose 1 life.",
    )],
    ..oracle::KOTHOPHED_SOUL_HOARDER
};
