use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each land with an activated ability that isn't a mana ability doesn't untap during its controller's untap step" (CR 502.3,
/// 605.1a): a land on the battlefield with one activated ability that is not a mana ability, as it is now.
fn land_with_an_activated_ability_that_isnt_a_mana_ability(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Land) && q.chars(id).abilities().any(|a| q.activated_ability(a).is_some_and(|d| !d.is_mana_ability()))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this artifact enters, draw a card.")],
    untap_bans: &[land_with_an_activated_ability_that_isnt_a_mana_ability],
    ..oracle::TSABOS_WEB
};
