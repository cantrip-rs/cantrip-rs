use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

/// "Each creature with the greatest mana value" (CR 202.3, 604.1): every creature on the battlefield, whoever controls it, that no
/// other creature there has a greater mana value than, so tied creatures all count (the ruling). Asked again whenever
/// characteristics are computed, so it follows creatures as they come and go; an {X} in a cost there is 0 (CR 202.3e).
fn has_the_greatest_mana_value(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if !so_far.is(CardType::Creature) {
        return false;
    }
    let its = q.mana_value(affected, so_far);
    !q.state().battlefield().iter().any(|&id| {
        let other = q.chars(id);
        other.is(CardType::Creature) && q.mana_value(id, &other) > its
    })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        has_the_greatest_mana_value,
        protection::from_each_color_apply,
        "Each creature with the greatest mana value has protection from each color.",
    )],
    ..oracle::FAVOR_OF_THE_MIGHTY
};
