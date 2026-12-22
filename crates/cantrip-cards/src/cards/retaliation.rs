use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked by a creature" (CR 509.3d): each creature blocking it triggers the ability once.
fn when_this_creature_becomes_blocked_by_a_creature(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { attacker, .. } if *attacker == asker.source => Fired::PLAIN,
        _ => None,
    }
}

/// "Creatures you control have \"Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of
/// turn.\"" (CR 611.3a, 613.1f). Each creature this card's controller controls has a trigger of its own; a creature an
/// opponent controls has none (CR 109.5).
/// The trigger's effect is `effects::this_gets::<1, 1>`: "this creature gets +1/+1 until end of turn" (CR 611.2a, 613.4c),
/// one bonus for each blocking creature that triggered it.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::BLOCKS, when_this_creature_becomes_blocked_by_a_creature),
        effects::this_gets::<1, 1>,
        "Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have \"Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.\"",
    )],
    ..oracle::RETALIATION
};
