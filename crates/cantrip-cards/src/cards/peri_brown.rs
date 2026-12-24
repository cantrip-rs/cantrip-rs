use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, triggers};
use cantrip_oracle as oracle;

/// "The first historic spell you cast each turn has convoke" (CR 702.51a, 700.6): historic as it is cast, with no other historic
/// spell cast by Peri's controller this turn, one cast before Peri came to the battlefield included.
fn first_historic_spell_has_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    let convoke = caster == q.controller(source) && cost_reduction::first_spell_you_cast_this_turn(q, spell, caster, triggers::is_historic_chars);
    PayWith { convoke, ..PayWith::NONE }
}

pub static CARD: CardDef = CardDef { grants_pay_with: &[first_historic_spell_has_convoke], ..oracle::PERI_BROWN };
