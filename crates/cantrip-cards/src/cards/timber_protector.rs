use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Treefolk and Forests you control" (CR 205.3, 612.2): every other permanent of its controller that the earlier layers
/// made a Treefolk or a Forest; "other" leaves this one out of both (the ruling).
fn other_treefolk_and_forests(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    affected != source
        && (so_far.has_subtype(words.subtype(Subtype::Treefolk)) || so_far.has_subtype(words.subtype(Subtype::Forest)))
        && q.controller(affected) == q.controller(source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Treefolk) }>,
            statics::plus_pt::<1, 1>,
            "Other Treefolk creatures you control get +1/+1.",
        ),
        static_ability(Layer::Ability, other_treefolk_and_forests, statics::have_indestructible, "Other Treefolk and Forests you control have indestructible."),
    ],
    ..oracle::TIMBER_PROTECTOR
};
