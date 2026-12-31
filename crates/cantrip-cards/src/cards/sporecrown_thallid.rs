use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Fungus or Saproling" (CR 205.3m, 613.4c): once, for one that is both (the
/// ruling), the words read through the source's text (CR 612.2).
fn your_other_fungi_and_saprolings(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    other_creatures_you_control(q, source, affected, so_far)
        && (so_far.has_subtype(words.subtype(Subtype::Fungus)) || so_far.has_subtype(words.subtype(Subtype::Saproling)))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_other_fungi_and_saprolings,
        plus_pt::<1, 1>,
        "Each other creature you control that's a Fungus or Saproling gets +1/+1.",
    )],
    ..oracle::SPORECROWN_THALLID
};
