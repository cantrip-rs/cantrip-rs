use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Elf creatures get +1/+1 and have forestwalk." One static ability, one effect in two layers (CR 613.6): forestwalk in
/// layer 6 (CR 613.1f, 702.14), +1/+1 in layer 7c (CR 613.4c) to the same objects. "Other Elf creatures" is every other creature
/// that is an Elf, whoever controls it (the rulings), as the earlier layers made it: a noncreature Elf (Firdoch Core) gets
/// neither. Elf and Forest are words of its text (CR 612.2).
const TEXT: &str = "Other Elf creatures get +1/+1 and have forestwalk.";

fn other_elf_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && statics::other_of_subtype::<{ lands::sub(Subtype::Elf) }>(q, source, affected, chars)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, other_elf_creatures, statics::have_landwalk::<{ lands::sub(Subtype::Forest) }>, TEXT),
        static_ability(Layer::PtModify, other_elf_creatures, statics::plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::ELVISH_CHAMPION
};
