use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// Combat damage (CR 120.2a); the core has compared whom it is dealt to (the effect's `to`, you).
fn combat_damage(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat)
}

fn turn_the_tables(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, attacker, Target::Player(item.controller), Target::Object(attacker));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], turn_the_tables),
    granted_replacements: &[redirection::all_damage(combat_damage,
        "All combat damage that would be dealt to you this turn is dealt to target attacking creature instead.")],
    ..oracle::TURN_THE_TABLES
};
