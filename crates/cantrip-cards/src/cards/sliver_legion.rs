use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "+1/+1 for each other Sliver on the battlefield" (CR 613.4c): the Slivers under either controller, creatures or not,
/// other than the creature that gets the bonus. The type is read through the words of the source's text (CR 612.2).
fn plus_one_for_each_other_sliver(q: &dyn LayerQuery, source: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let sliver = q.words(source).subtype(Subtype::Sliver);
    let others = q.state().battlefield().iter().filter(|&&id| id != creature && q.chars(id).has_subtype(sliver)).count() as i32;
    chars.power = chars.power.map(|v| v + others);
    chars.toughness = chars.toughness.map(|v| v + others);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        plus_one_for_each_other_sliver,
        "All Sliver creatures get +1/+1 for each other Sliver on the battlefield.",
    )],
    ..oracle::SLIVER_LEGION
};
