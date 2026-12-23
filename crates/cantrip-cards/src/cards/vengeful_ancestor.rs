use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a goaded creature attacks": any creature that some player goads, whoever goaded it, when it is declared as an attacker
/// (CR 508.1m, 603.2). The trigger is about the attacking creature, so it reads that creature's controller.
fn goaded_creature_attacks(q: &dyn Query, _me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if !q.goaders(*attacker).is_empty() => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

const GOADED_CREATURE_ATTACKS: Trigger = when_asked(EventMask::ATTACKS, goaded_creature_attacks);

/// "it deals 1 damage to its controller" (CR 120.3): the goaded creature is the source, its controller the player it hits.
fn damage_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let player = g.controller(creature);
    g.damage(creature, Target::Player(player), 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS_OR_ATTACKS, goad::goad_first_target, "Whenever this creature enters or attacks, goad target creature.")
            .targets(&[targets::CREATURE]),
        triggered(GOADED_CREATURE_ATTACKS, damage_its_controller, "Whenever a goaded creature attacks, it deals 1 damage to its controller."),
    ],
    ..oracle::VENGEFUL_ANCESTOR
};
