use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// Damage to this creature or to you (CR 109.5): all of it dealt at the same time is one time damage is dealt (CR 120.4).
fn to_this_creature_or_you(_: &dyn Query, asker: &Asker, this: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target == Target::Object(this) || d.target == Target::Player(asker.controller))
}

/// The effect names no single recipient (`to`): its definition says whose damage it replaces.
fn redirect_the_next_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(into) = redirection::legal_target(g, item, 0) {
        redirection::this_turn(g, item, 0, item.object, Target::None, into);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{W}"), redirect_the_next_hit,
        "{5}{W}: The next time damage would be dealt to this creature and/or you this turn, that damage is dealt to any target instead.")
        .targets(&[targets::ANY])],
    granted_replacements: &[redirection::next_time(to_this_creature_or_you,
        "The next time damage would be dealt to this creature and/or you this turn, that damage is dealt to any target instead.")],
    ..oracle::GLARECASTER
};
