use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Soldier creatures get +1/+1 and have first strike." One static ability in two layers (CR 613.6): first strike in
/// layer 6 (CR 613.1f, 702.7), +1/+1 in layer 7c (CR 613.4c), to the same objects: every other creature, whoever controls it,
/// that is a Soldier as the earlier layers made it. Soldier is a word of its text (CR 612.2).
const TEXT: &str = "Other Soldier creatures get +1/+1 and have first strike.";

fn other_soldier_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && statics::other_of_subtype::<{ lands::sub(Subtype::Soldier) }>(q, source, affected, chars)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, other_soldier_creatures, statics::have_first_strike, TEXT),
        static_ability(Layer::PtModify, other_soldier_creatures, statics::plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::FIELD_MARSHAL
};
