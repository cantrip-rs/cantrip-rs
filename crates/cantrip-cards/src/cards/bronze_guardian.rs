use cantrip_api::*;
use cantrip_mechanics::{statics, triggers::ward};
use cantrip_oracle as oracle;

const WARD: &str = "Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)";

/// "Other artifacts you control" (CR 109.5): every artifact permanent of the source's controller but the source.
fn other_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Artifact) && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "Other artifacts you control have ward {2}" gives each a ward ability of its own (CR 113.2c, `grant_delayed_ability`); the
/// power is the characteristic-defining count of the artifacts you control, in every zone (CR 604.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ward::<2>(WARD)],
    delayed: &[ward::<2>(WARD)],
    statics: &[
        static_ability(Layer::Ability, other_artifacts_you_control, statics::grant_delayed_ability, "Other artifacts you control have ward {2}."),
        characteristic_defining(
            Layer::PtDefine,
            statics::power_is_artifacts_you_control,
            "Bronze Guardian's power is equal to the number of artifacts you control.",
        )
        .lost_pt(0, 5),
    ],
    ..oracle::BRONZE_GUARDIAN
};
