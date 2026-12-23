use cantrip_api::*;
use cantrip_mechanics::{effects, same_name};
use cantrip_oracle as oracle;

/// "Activate only if you control three or more lands with the same name." (CR 602.5b, 201.2): asked as the ability is
/// activated. Any one of the lands may be among the three, so each land this player controls is counted against the others.
fn three_lands_with_the_same_name(q: &dyn Query, asker: &Asker) -> bool {
    let lands: Vec<ObjectId> = q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).is(CardType::Land)).collect();
    lands.iter().any(|&a| lands.iter().filter(|&&b| same_name(q, a, b)).count() >= 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), |g, item| effects::draw(g, item, 1), "{2}, {T}: Draw a card. Activate only if you control three or more lands with the same name.")
        .condition(three_lands_with_the_same_name)],
    ..oracle::ENDLESS_ATLAS
};
