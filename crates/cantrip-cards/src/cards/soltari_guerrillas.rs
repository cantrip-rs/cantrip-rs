use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "The next time this creature would deal combat damage to an opponent this turn, it deals that damage to target creature instead.";

/// "The next time this creature would deal combat damage to an opponent" (CR 614.1a): the effect is on this creature (`affected`), and "an
/// opponent" is one of the player who activated the ability.
fn next_combat_damage_to_an_opponent(q: &dyn Query, asker: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.combat && d.source == affected && matches!(d.target, Target::Player(p) if q.state().opponents(asker.controller).any(|o| o == p)))
}

/// The ability makes a redirection effect (CR 614.9) that lasts until end of turn or until it has applied once. It names no
/// recipient (`to`), which leaves that to `next_combat_damage_to_an_opponent`, and names the target as the creature dealt the damage
/// instead (`into`).
fn redirect_next_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::Object(creature), value: 0 };
    g.add_effect(item.object, item.object, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{0}"), redirect_next_combat_damage, "{0}: The next time this creature would deal combat damage to an opponent this turn, it deals that damage to target creature instead.")
        .targets(&[targets::CREATURE])],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        next_combat_damage_to_an_opponent,
        replacements::dealt_to_the_named_creature_instead,
        "that damage is dealt to the creature instead",
    )
    .once()
    .text(TEXT)],
    ..oracle::SOLTARI_GUERRILLAS
};
