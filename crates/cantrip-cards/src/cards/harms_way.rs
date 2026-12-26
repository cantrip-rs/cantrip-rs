use cantrip_api::*;
use cantrip_mechanics::{prevention, redirection, targets};
use cantrip_oracle as oracle;

/// The target is chosen as the spell is cast, the source as it resolves (CR 609.7a). The effect names no single recipient (`to`):
/// its definition says whose damage it replaces.
fn redirect_the_next_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(into) = redirection::legal_target(g, item, 0) else { return Ok(()) };
    if let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? {
        redirection::next_damage_this_turn(g, item, 0, source, Target::None, into, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], redirect_the_next_two),
    granted_replacements: &[redirection::next_damage(redirection::from_chosen_source_to_you_or_your_permanents,
        "The next 2 damage that a source of your choice would deal to you and/or permanents you control this turn is dealt to any target instead.")],
    ..oracle::HARMS_WAY
};
