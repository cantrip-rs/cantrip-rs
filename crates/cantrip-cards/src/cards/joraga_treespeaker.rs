use cantrip_api::*;
use cantrip_mechanics::{lands, level_up, statics};
use cantrip_oracle as oracle;

/// LEVEL 5+: "Elves you control" (CR 711.2a, 613.1f, 205.3m), Joraga Treespeaker among them, only while it has five or more level
/// counters.
fn your_elves_at_level_five(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    level_up::in_band::<5, { i32::MAX }>(q.state(), source) && statics::your_of_subtype::<{ lands::sub(Subtype::Elf) }>(q, source, affected, so_far)
}

/// Level up (CR 702.87a); the level symbols' abilities are there while the level counters are in their range (CR 711.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{G}"), "Level up {1}{G}"),
        mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}.").condition(level_up::band_condition::<1, 4>),
    ],
    delayed: &[mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}.")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 4>, statics::base_pt::<1, 2>, "LEVEL 1-4: 1/2"),
        static_ability(Layer::PtSet, level_up::this_in_band::<5, { i32::MAX }>, statics::base_pt::<1, 4>, "LEVEL 5+: 1/4"),
        static_ability(Layer::Ability, your_elves_at_level_five, statics::grant_delayed_ability, "Elves you control have \"{T}: Add {G}{G}.\""),
    ],
    keywords: Keywords::NONE,
    ..oracle::JORAGA_TREESPEAKER
};
