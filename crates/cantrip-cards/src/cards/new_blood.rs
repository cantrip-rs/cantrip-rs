use cantrip_api::*;
use cantrip_mechanics::{lands, targets, text_change, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Gain control of target creature. Change the text of that creature by replacing all instances of one creature type with
/// Vampire." (CR 613.1b, 612.1-2): both with no end (CR 611.2a). The type replaced is any creature type, chosen as the spell
/// resolves whether or not the creature's text has it (CR 608.2d, its rulings); "Vampire" is read through this spell's own words.
fn take_and_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    g.end_sentence();
    let from = text_change::one_subtype(g, item.controller, item.object, Subtype::CREATURE_TYPES.to_vec(), WordUse::Replaced)?;
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    text_change::change(g, item.object, creature, (Word::Subtype(from), Word::Subtype(vampire)), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, tap an untapped Vampire you control" (CR 601.2b): one that has just come in too.
    additional_cost: Some(Cost::tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>)),
    spell: spell(&[targets::CREATURE], take_and_turn),
    ..oracle::NEW_BLOOD
};
