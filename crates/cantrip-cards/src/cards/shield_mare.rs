use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters or becomes the target of a spell or ability an opponent controls" (CR 603.2, 603.6a): one ability with
/// two trigger events.
fn enters_or_becomes_an_opponents_target(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, source, event).or_else(|| intrinsic::ward_matches(q, source, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::BECAME_TARGET.0), enters_or_becomes_an_opponents_target),
        effects::gain_life_amount::<3>,
        "When this creature enters or becomes the target of a spell or ability an opponent controls, you gain 3 life.",
    )],
    block_rules: &[combat::cant_be_blocked_by_color::<{ Color::Red as u8 }>],
    ..oracle::SHIELD_MARE
};
