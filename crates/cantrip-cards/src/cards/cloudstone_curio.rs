use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// The permanent types (CR 110.4): Kindred is a card type and no permanent type.
const PERMANENT_TYPES: [CardType; 6] =
    [CardType::Artifact, CardType::Battle, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker];

/// "Whenever a nonartifact permanent you control enters" (CR 603.6a), about that permanent: as the layers made it, a token too.
fn nonartifact_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && !q.chars(*new).is(CardType::Artifact) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "You may return another permanent you control that shares a permanent type with it to its owner's hand" (CR 608.2d, 608.2h):
/// chosen as this resolves, not targeted. The permanent that entered is judged as it is then, or as it last was on the
/// battlefield if it has left.
fn return_one_that_shares_a_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    let types = g.chars(entered);
    let you = item.controller;
    let candidates: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| id != entered && PERMANENT_TYPES.into_iter().any(|t| types.is(t) && g.chars(id).is(t)))
        .collect();
    let rule = select::cards(select::up_to(1)).called("permanent to return to its owner's hand");
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, candidates, rule)?;
    if let Some(&permanent) = chosen.first() {
        g.return_to_hand(&[permanent]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nonartifact_permanent_you_control_enters),
        return_one_that_shares_a_type,
        "Whenever a nonartifact permanent you control enters, you may return another permanent you control that shares a permanent type with it to its owner's hand.",
    )],
    ..oracle::CLOUDSTONE_CURIO
};
