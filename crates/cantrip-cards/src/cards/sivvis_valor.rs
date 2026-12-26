use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// "If you control a Plains" (CR 118.9): a permanent with the Plains land type, whatever its name, the word read through the spell's
/// own words (CR 612.1).
fn control_a_plains(q: &dyn Query, asker: &Asker) -> bool {
    let plains = q.words(asker.source).subtype(Subtype::Plains);
    q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).has_subtype(plains))
}

/// All damage to the target is dealt to the player who cast the spell (CR 109.5, 614.9).
fn take_it_all(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, creature, Target::Object(creature), Target::Player(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[way(cantrip_mechanics::TAP_AN_UNTAPPED_CREATURE, ZoneKind::Hand, "Tap an untapped creature you control").condition(control_a_plains)],
    spell: spell(&[targets::CREATURE], take_it_all),
    granted_replacements: &[redirection::all_damage(redirection::to_whom_it_names,
        "All damage that would be dealt to target creature this turn is dealt to you instead.")],
    ..oracle::SIVVIS_VALOR
};
