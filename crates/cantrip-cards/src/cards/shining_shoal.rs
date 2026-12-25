use cantrip_api::*;
use cantrip_mechanics::{mana_value_x, prevention, redirection, targets};
use cantrip_oracle as oracle;

/// "... that a source of your choice would deal to you and/or creatures you control" (CR 609.7a, 109.5): a permanent of yours is
/// protected while it is a creature.
fn from_chosen_source_to_you_or_your_creatures(q: &dyn Query, asker: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    redirection::from_chosen_source_to_you_or_your_permanents(q, asker, chosen, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.target.object().is_none_or(|id| q.chars(id).is(CardType::Creature)))
}

/// The target is chosen as the spell is cast, the source as it resolves (CR 609.7a). The effect names no single recipient (`to`):
/// its definition says whose damage it replaces.
fn redirect_the_next_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(into) = redirection::legal_target(g, item, 0) else { return Ok(()) };
    if let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? {
        redirection::next_damage_this_turn(g, item, 0, source, Target::None, into, item.x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mana_value_x::shoal::<{ Color::White as u8 }>("Exile a white card with mana value X from your hand")],
    spell: spell(&[targets::ANY], redirect_the_next_x),
    granted_replacements: &[redirection::next_damage(from_chosen_source_to_you_or_your_creatures,
        "The next X damage that a source of your choice would deal to you and/or creatures you control this turn is dealt to any target instead.")],
    ..oracle::SHINING_SHOAL
};
