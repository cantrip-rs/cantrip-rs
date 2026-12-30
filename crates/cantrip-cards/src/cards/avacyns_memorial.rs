use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other legendary permanents you control" (CR 613.1f): every legendary permanent under its controller's control but this
/// one.
fn other_legendary_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && statics::other_permanents_you_control(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_legendary_permanents_you_control,
        statics::have_indestructible,
        "Other legendary permanents you control have indestructible.",
    )],
    ..oracle::AVACYNS_MEMORIAL
};
