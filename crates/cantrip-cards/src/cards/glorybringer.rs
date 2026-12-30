use cantrip_api::*;
use cantrip_mechanics::{effects, exert, targets};
use cantrip_oracle as oracle;

/// "Target non-Dragon creature an opponent controls" (CR 115.1); "Dragon" is read through this card's text (CR 612.2).
fn non_dragon_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let dragon = q.words(asker.source).subtype(Subtype::Dragon);
    targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && !q.chars(id).has_subtype(dragon) && q.controller(id) != asker.controller
}

/// Flying and haste are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        effects::damage_first_target::<4>,
        "You may exert this creature as it attacks. When you do, it deals 4 damage to target non-Dragon creature an opponent controls.",
    )
    .targets(&[target(non_dragon_creature_an_opponent_controls)])],
    ..oracle::GLORYBRINGER
};
