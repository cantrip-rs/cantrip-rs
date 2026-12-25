use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "If it was blocked this turn" (CR 603.4, 509.1h): the creature became blocked this turn, as its own event, so it counts after combat
/// too. Its battlefield object is the one the event names, and a block in an earlier turn does not count.
fn it_was_blocked_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().select(EventQuery::kind(EventMask::BECAME_BLOCKED).this_turn().object(asker.source)).next().is_some()
}

/// "When this creature dies, if it was blocked this turn, you gain 4 life." (CR 603.4, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::gain_life_amount::<4>,
        "When this creature dies, if it was blocked this turn, you gain 4 life.",
    )
    .condition(it_was_blocked_this_turn)],
    ..oracle::FYNDHORN_DRUID
};
