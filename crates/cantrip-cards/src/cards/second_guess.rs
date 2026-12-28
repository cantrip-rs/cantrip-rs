use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target spell that's the second spell cast this turn" (CR 115.1, 601.2i): the second of all the casts of the turn, whoever cast
/// the first, however many came after, and whether or not the first has resolved (the rulings). A copy is not cast, so it is never
/// that spell and isn't counted.
fn second_spell_cast_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.history().casts().nth(1).is_some_and(|cast| cast.spell == id))
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(second_spell_cast_this_turn)], effects::counter_first_target), ..oracle::SECOND_GUESS };
