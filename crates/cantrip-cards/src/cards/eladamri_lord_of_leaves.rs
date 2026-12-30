use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Other Elf creatures have forestwalk." and "Other Elves have shroud." (CR 604.1, 702.14, 702.18a, 613.1f): forestwalk goes to
/// the other Elf creatures whoever controls them, and shroud to every other Elf permanent, an opponent's included, since the
/// second line names no controller. Eladamri itself is neither (it is not "other"). Elf and Forest are words of its text (CR 612.2).
fn other_elf_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && statics::other_of_subtype::<{ lands::sub(Subtype::Elf) }>(q, source, affected, chars)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, other_elf_creatures, statics::have_landwalk::<{ lands::sub(Subtype::Forest) }>, "Other Elf creatures have forestwalk."),
        static_ability(
            Layer::Ability,
            statics::other_of_subtype::<{ lands::sub(Subtype::Elf) }>,
            statics::have_shroud,
            "Other Elves have shroud.",
        ),
    ],
    ..oracle::ELADAMRI_LORD_OF_LEAVES
};
