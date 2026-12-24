use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "an enchantment source": the types of the source a copied ability may come from.
const ENCHANTMENT_SOURCE: u16 = TypeSet::of(&[CardType::Enchantment]).0;

/// "Other enchantment creatures you control" (CR 613.4c, types as made by CR 613.1d): a creature under the source's controller's control that is also an
/// enchantment as the earlier layers made it (an animated enchantment counts), other than the source itself.
fn other_enchantment_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Enchantment) && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_enchantment_creatures_you_control, plus_pt::<1, 1>, "Other enchantment creatures you control get +1/+1.")],
    abilities: &[ability(
        cost("{G}, {T}"),
        copy::copy_target_ability,
        "{G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You may choose new targets for the copy.",
    )
    .targets(&[target(targets::your_ability_from_a_source_of_types::<ENCHANTMENT_SOURCE>)])],
    ..oracle::WEAVER_OF_HARMONY
};
