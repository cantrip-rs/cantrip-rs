use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Activate only if you've cast a noncreature spell this turn." (CR 602.5b): asked as the ability is activated, of the
/// event history, so a countered spell counts too.
fn cast_a_noncreature_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).any(|cast| !cast.is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), |g, item| effects::draw(g, item, 1), "{2}, {T}: Draw a card. Activate only if you've cast a noncreature spell this turn.")
        .condition(cast_a_noncreature_spell_this_turn)],
    ..oracle::TAPESTRY_OF_THE_AGES
};
