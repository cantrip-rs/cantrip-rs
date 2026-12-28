use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Combat damage blue creatures and black creatures would deal" (CR 615.1, 510.2): the creature is asked its colors as it would
/// deal the damage, since the effect changes no object's characteristics and so is not limited to the creatures there were as it
/// began (CR 611.2c). A creature that is both is one of them. The colors are the source's words (CR 612.1).
fn combat_damage_by_blue_or_black_creatures(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    let words = q.words(asker.source);
    let colors = q.chars(d.source).colors;
    d.combat && prevention::damage_by_a_creature(q, d) && [Color::Blue, Color::Black].into_iter().any(|c| colors.has(words.color(c)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}{G}{W}"),
        prevention::all_combat_damage_listed_first_this_turn,
        "{R}{G}{W}: Prevent all combat damage blue creatures and black creatures would deal this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all combat damage by blue creatures and black creatures",
        applies: combat_damage_by_blue_or_black_creatures,
        text: "Prevent all combat damage blue creatures and black creatures would deal this turn.",
        ..prevention::COMBAT_DAMAGE
    }],
    ..oracle::RADIANT_KAVU
};
