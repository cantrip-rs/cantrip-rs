use cantrip_api::*;
use cantrip_mechanics::storm;
use cantrip_oracle as oracle;

/// "Aeve enters with a +1/+1 counter on it for each other Ooze you control" (CR 614.1c, 614.12): the Oozes, creatures or not, already on
/// the battlefield under the player it enters under. Storm's copies resolve one at a time, so each counts those before it.
fn enters_with_a_counter_for_each_other_ooze(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let ooze = g.words_as_enters(entering).subtype(Subtype::Ooze);
    let oozes = g.permanents_of(entering.controller).into_iter().filter(|&id| id != entering.object && g.chars(id).has_subtype(ooze)).count();
    entering.counters[CounterKind::PlusOne as usize] += oozes as i32;
    Ok(())
}

/// "Aeve isn't legendary if it's a token" (CR 205.4a, 613.1d, 111.1): this permanent alone, and only as a token; whatever makes it
/// legendary later in the layer wins (CR 613.7).
fn this_if_it_is_a_token(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && view.state().obj(source).token
}

fn not_legendary(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.supertypes.legendary = false;
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_for_each_other_ooze),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. Copies become tokens.)")],
    statics: &[static_ability(Layer::Type, this_if_it_is_a_token, not_legendary, "Aeve isn't legendary if it's a token.")],
    ..oracle::AEVE_PROGENITOR_OOZE
};
