use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +1/+0 and can't be blocked this turn." (CR 611.2a, 509.1b, 608.2b): every target still legal as
/// the Adventure resolves is pumped and made unblockable as one instruction (CR 611.2c for the effects that last). With no target chosen
/// it resolves and does nothing. Only Aquatic Ingress prints this combination, so it is local to this card.
fn targets_get_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            cantrip_mechanics::pump(g, item.object, creature, 1, 0);
            g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
        }
        Ok(())
    })
}

/// The Adventure, Aquatic Ingress: up to two target creatures, zero, one or two chosen (CR 115.1).
pub static AQUATIC_INGRESS: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], targets_get_and_cant_be_blocked),
    ..oracle::AQUATIC_INGRESS
};

/// "When this creature enters, creatures your opponents control get -4/-0 until end of turn." (CR 603.1, 611.2c): the creatures are those
/// each opponent controls as the trigger resolves, and a creature that enters later is not changed (`creatures_your_opponents_control_get`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::creatures_your_opponents_control_get::<-4, 0>,
        "When this creature enters, creatures your opponents control get -4/-0 until end of turn.",
    )],
    adventure: Some(&AQUATIC_INGRESS),
    ..oracle::SEA_HAG
};

pub static EXTRA: &[&CardDef] = &[&AQUATIC_INGRESS];
