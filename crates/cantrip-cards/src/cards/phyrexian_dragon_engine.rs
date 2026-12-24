use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw three cards", "Discard, draw three", "Keep your hand");

/// "When this creature enters from your graveyard": its controller's own graveyard, not anyone else's.
fn enters_from_your_graveyard(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if *new == source && to.is(ZoneKind::Battlefield) && *from == Zone::graveyard(q.controller(source)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// You may discard your hand. If you do, draw three cards (an empty hand discarded still counts).
fn rummage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        g.draw(item.controller, 3);
    }
    Ok(())
}

/// Melds with Mishra, Claimed by Gix into Mishra, Lost to Phyrexia (CR 713.1a): the content's `meld`, which Mishra's ability
/// carries out.
pub static CARD: CardDef = CardDef {
    abilities: &[
        unearth::ability(mana("{3}{R}{R}"), "Unearth {3}{R}{R}"),
        triggered(when(EventMask::ZONE_CHANGE, enters_from_your_graveyard), rummage, "When this creature enters from your graveyard, you may discard your hand. If you do, draw three cards."),
    ],
    delayed: &[unearth::EXILE],
    meld: Some(Meld { with: "Mishra, Claimed by Gix", into: &super::mishra_claimed_by_gix::LOST_TO_PHYREXIA }),
    ..oracle::PHYREXIAN_DRAGON_ENGINE
};
