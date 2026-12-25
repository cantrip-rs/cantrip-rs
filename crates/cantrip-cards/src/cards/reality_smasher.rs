use cantrip_api::intrinsic;
use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell an opponent controls" (CR 603.2, 115.1): ward's event, of a spell only.
fn spell_an_opponent_targets_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    intrinsic::ward_matches(q, source, event).filter(|fired| matches!(fired.subject, Target::Object(_)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, spell_an_opponent_targets_this),
        triggers::counter_unless_its_controller_discards,
        "Whenever this creature becomes the target of a spell an opponent controls, counter that spell unless its controller discards a card.",
    )],
    ..oracle::REALITY_SMASHER
};
