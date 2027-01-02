use cantrip_api::*;
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_oracle as oracle;

/// "Other legendary creatures you control" (CR 205.4a, 613.4c): the other creatures its controller controls that are legendary as
/// the earlier layers make them.
fn other_legendary_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && statics::other_creatures_you_control(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_legendary_creatures_you_control,
        plus_pt::<2, 2>,
        "Other legendary creatures you control get +2/+2.",
    )],
    ..oracle::ARVAD_THE_CURSED
};
