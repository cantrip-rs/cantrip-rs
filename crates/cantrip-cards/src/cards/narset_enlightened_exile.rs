use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ATTACKS};
use cantrip_mechanics::{copy, statics, targets};
use cantrip_oracle as oracle;

/// "Whenever Narset attacks, exile target noncreature, nonland card with mana value less than Narset's power from a graveyard
/// and copy it" (CR 115.1, 202.3, 608.2h): any graveyard, and Narset's power as the target is chosen and again as the
/// ability resolves (CR 608.2b), as it last was if Narset has left the battlefield.
fn noncreature_nonland_card_in_a_graveyard_with_mana_value_less_than_its_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let power = targets::power_or_last_known(q, asker.source);
    matches!(t, Target::Object(id)
        if (targets::CARD_IN_A_GRAVEYARD.filter)(q, asker, t)
            && !q.chars(id).is(CardType::Creature)
            && !q.chars(id).is(CardType::Land)
            && (q.mana_value(id) as i32) < power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        copy::exile_first_target_and_may_cast_a_copy_without_paying,
        "Whenever Narset attacks, exile target noncreature, nonland card with mana value less than Narset's power from a graveyard and copy it. You may cast the copy without paying its mana cost.",
    )
    .targets(&[target(noncreature_nonland_card_in_a_graveyard_with_mana_value_less_than_its_power)])],
    delayed: &[triggers::PROWESS],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have prowess.",
    )],
    ..oracle::NARSET_ENLIGHTENED_EXILE
};
