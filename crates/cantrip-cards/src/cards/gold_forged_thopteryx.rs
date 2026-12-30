use cantrip_api::*;
use cantrip_mechanics::{statics, triggers::ward};
use cantrip_oracle as oracle;

/// "Each legendary permanent you control" (CR 205.4d, 109.5): every permanent of the source's controller with the legendary
/// supertype as the earlier layers made it, creature or not.
fn legendary_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// Each gets a ward ability of its own (CR 113.2c, `grant_delayed_ability`), beside any it already has (CR 702.21).
pub static CARD: CardDef = CardDef {
    delayed: &[ward::<2>("Ward {2} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[static_ability(
        Layer::Ability,
        legendary_permanents_you_control,
        statics::grant_delayed_ability,
        "Each legendary permanent you control has ward {2}.",
    )],
    ..oracle::GOLD_FORGED_THOPTERYX
};
