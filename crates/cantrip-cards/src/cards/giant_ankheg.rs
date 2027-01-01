use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

const WARD_2: AbilityDef =
    triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)");

fn have_trample_and_ward(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_trample(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

/// Trample is a core keyword; its ward is its own ability and, as `delayed`, the one it grants: "Other creatures you control
/// have trample and ward {2}." (CR 702.21a, 613.1f). Each creature gets a ward ability of its own (CR 113.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[WARD_2],
    delayed: &[WARD_2],
    statics: &[static_ability(Layer::Ability, statics::other_creatures_you_control, have_trample_and_ward, "Other creatures you control have trample and ward {2}.")],
    ..oracle::GIANT_ANKHEG
};
