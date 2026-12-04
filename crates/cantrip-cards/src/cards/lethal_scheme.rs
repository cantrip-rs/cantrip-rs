use cantrip_api::*;
use cantrip_mechanics::{connive_each, effects, targets};
use cantrip_oracle as oracle;

/// "Each creature that convoked this spell" (CR 702.51c, 608.2h): the creatures that convoked it, each judged as it is now if
/// it is still on the battlefield and as it last existed there if it has left. One that left still connives (the rulings,
/// CR 701.50b); one still on the battlefield that is no longer a creature is not a creature that convoked it (CR 109.2),
/// nor is one phased out, which is treated as though it doesn't exist (CR 702.26b).
fn convoking_creatures(q: &dyn Query, spell: ObjectId) -> Vec<ObjectId> {
    q.history()
        .convoked(spell)
        .filter(|&c| {
            if is_live(q, c) {
                q.obj(c).zone.is(ZoneKind::Battlefield) && q.chars(c).is(CardType::Creature)
            } else {
                q.state().last_known(c).is_some_and(|l| l.types.has(CardType::Creature))
            }
        })
        .collect()
}

/// "Destroy target creature or planeswalker. Each creature that convoked this spell connives." Destroy (CR 701.8), then the
/// convokers connive one at a time in the order their controller chooses (CR 701.50a, 701.50c) - whether or not the target
/// was destroyed, since the spell resolved (CR 608.2b).
fn destroy_then_convokers_connive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let convokers = convoking_creatures(g, item.object);
    connive_each(g, &convokers, item.object)
}

// Convoke (CR 702.51a) is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_then_convokers_connive), ..oracle::LETHAL_SCHEME };
