use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::base_pt;
use cantrip_oracle as oracle;

/// "This creature can't be blocked except by black creatures" (CR 509.1b), in force at LEVEL 3+ (CR 711.2a). Checked as blockers
/// are declared: a creature that is not black may not block the attacker `source` while the band holds.
fn only_black_creatures_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker
        || !level_up::in_band::<3, { i32::MAX }>(q.state(), source)
        || q.chars(blocker).colors.has(q.words(source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{4}"), "Level up {4}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 2>, base_pt::<3, 3>, "LEVEL 1-2: 3/3"),
        static_ability(Layer::PtSet, level_up::this_in_band::<3, { i32::MAX }>, base_pt::<5, 5>, "LEVEL 3+: 5/5"),
    ],
    block_rules: &[only_black_creatures_block],
    ..oracle::ZULAPORT_ENFORCER
};
