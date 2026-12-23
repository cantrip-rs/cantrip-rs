use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring, triggers};
use cantrip_oracle as oracle;

/// "Target creature with lesser power" (CR 115.1, 208.1): with power less than this creature's, both as they are when the target is
/// chosen and again as the ability resolves (CR 608.2b), this creature's last known power if it has left (CR 608.2h).
fn creature_with_lesser_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|p| p < targets::power_or_last_known(q, asker.source)))
}

/// "Gain control of up to one target creature with lesser power for as long as you control this creature. Then the Ring tempts you."
/// (CR 611.2b, 701.54a): the creature just taken may be the Ring-bearer. With no target chosen the Ring still tempts you.
fn gain_control_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_of_target_while_you_control_source(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_control_then_the_ring_tempts_you,
        "When this creature enters, gain control of up to one target creature with lesser power for as long as you control this creature. Then the Ring tempts you.",
    )
    .targets(&[up_to_one(creature_with_lesser_power)])],
    ..oracle::RANGERS_OF_ITHILIEN
};
