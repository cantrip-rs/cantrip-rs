use cantrip_api::*;
use cantrip_mechanics::{kicker, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage ... If this spell was kicked, prevent the next 6 damage this way instead." (CR 702.33e): the total
/// that is divided as the spell is cast (CR 601.2d), once it is known whether it is kicked (CR 601.2b).
fn three_or_six(q: &dyn Query, asker: &Asker, _: u32) -> u32 {
    if q.obj(asker.source).kicked > 0 { 6 } else { 3 }
}

/// "Kicker—Sacrifice a land." (CR 702.33a, 118.8): a cost that is not mana, not offered with no land to sacrifice. Every target has
/// at least 1 of the damage (CR 601.2d), so there are at most as many targets as damage; the share of a target that is illegal as
/// the spell resolves is lost (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], prevention::shield_each_target_its_share),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(three_or_six) }),
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without kicking", "Kicker\u{2014}Sacrifice a land"],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt this turn to any number of targets, divided as you choose. If this spell was kicked, prevent the next 6 damage this way instead.")],
    ..oracle::POLLEN_REMEDY
};
