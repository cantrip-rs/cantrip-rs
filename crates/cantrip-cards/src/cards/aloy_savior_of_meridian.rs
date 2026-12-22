use cantrip_api::*;
use cantrip_mechanics::{discover, targets};
use cantrip_oracle as oracle;

/// "Whenever one or more artifact creatures you control attack" (CR 508.1m, 603.2c): an artifact creature its controller declares
/// as an attacker. The attackers declared together are one batch (`once_per_batch`), each a subject.
fn you_attack_with_an_artifact_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && q.chars(*attacker).is(CardType::Artifact) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Discover X, where X is the greatest power among them" (CR 701.57a, 608.2h): "them" are the artifact creatures whose attack
/// triggered this, read as it resolves, each with the power it has now or, if it has left the battlefield, last had there.
fn discover_the_greatest_power_among_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // A greatest power below 0 is used as 0 (CR 107.1b).
    let greatest = g.event_objects(item).iter().map(|&attacker| targets::power_or_last_known(g, attacker)).fold(0, i32::max);
    discover::discover(g, item.controller, greatest as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_an_artifact_creature),
        discover_the_greatest_power_among_them,
        "In You, All Things Are Possible \u{2014} Whenever one or more artifact creatures you control attack, discover X, where X is the greatest power among them.",
    )
    .once_per_batch()],
    ..oracle::ALOY_SAVIOR_OF_MERIDIAN
};
