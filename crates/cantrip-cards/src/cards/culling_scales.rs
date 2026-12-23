use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonland permanent with the lowest mana value" (CR 115.1, 202.3): a nonland permanent on the battlefield, whoever
/// controls it, whose mana value is the least among all nonland permanents on the battlefield. Permanents tied for lowest are
/// all legal (the ability's text: "If two or more permanents are tied for lowest, target any one of them"). Judged again as
/// the ability resolves (CR 608.2b).
fn lowest_mana_value_nonland_permanent(q: &dyn Query, _asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    if !targets::permanent(q, id) || q.chars(id).is(CardType::Land) {
        return false;
    }
    let lowest = q
        .state()
        .apnap()
        .flat_map(|p| q.permanents_of(p))
        .filter(|&o| !q.chars(o).is(CardType::Land))
        .map(|o| q.mana_value(o))
        .min();
    lowest == Some(q.mana_value(id))
}

const LOWEST_MANA_VALUE_NONLAND_PERMANENT: TargetSpec = target(lowest_mana_value_nonland_permanent);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::destroy_first_target,
        "At the beginning of your upkeep, destroy target nonland permanent with the lowest mana value. (If two or more permanents are tied for lowest, target any one of them.)",
    )
    .targets(&[LOWEST_MANA_VALUE_NONLAND_PERMANENT])],
    ..oracle::CULLING_SCALES
};
