use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If a player drawing a card causes a triggered ability of a permanent you control to trigger, that ability triggers an
/// additional time." (CR 603.2d): an ability triggering on the draw itself, or on the card's move out of the library by it.
fn a_draw_triggers_again(_: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    matches!(event, Event::Drew { .. } | Event::ZoneChange { reason: ZoneReason::Draw, .. })
        && triggering.of_a_permanent_controlled_by(asker.controller)
}

pub static CARD: CardDef = CardDef {
    additional_triggers: &[a_draw_triggers_again],
    abilities: &[triggered(
        triggers::A_PLAYER_DRAWS_THEIR_SECOND_CARD,
        effects::plus_one_counter_on_this,
        "Whenever a player draws their second card each turn, put a +1/+1 counter on Krang.",
    )],
    ..oracle::KRANG_THE_ALL_POWERFUL
};
