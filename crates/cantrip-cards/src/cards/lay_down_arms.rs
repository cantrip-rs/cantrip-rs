use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Target creature with mana value less than or equal to the number of Plains you control." (CR 115.1, 202.3): the Plains are the
/// lands of that type (CR 205.3i), the type read through this card's text (CR 612.2), counted again as the spell resolves.
fn creature_with_mana_value_at_most_plains(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let plains = q.words(asker.source).subtype(Subtype::Plains);
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature)
        && q.mana_value(id) as usize <= permanents_with_subtype_you_control(q, asker.controller, plains))
}

/// "Exile target creature .... Its controller gains 3 life." (CR 608.2h): its controller as it last was on the battlefield.
fn exile_it_and_its_controller_gains_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    g.gain_life(controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_mana_value_at_most_plains)], exile_it_and_its_controller_gains_three),
    ..oracle::LAY_DOWN_ARMS
};
