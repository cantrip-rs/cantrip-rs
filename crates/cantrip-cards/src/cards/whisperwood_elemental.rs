use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, face-up nontoken creatures you control gain 'When this creature dies, manifest the top card of your
/// library.'" (CR 611.2c, 613.1f): those its controller controls as the ability resolves, and only those, whatever they become later;
/// each one's own controller manifests as it dies.
fn face_up_nontoken_creatures_gain_the_trigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gaining: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).face_down && !g.obj(id).token)
        .collect();
    instruction(g, |g| {
        for creature in gaining {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, manifest::controller_manifests, "At the beginning of your end step, manifest the top card of your library."),
        ability(
            SACRIFICE_THIS,
            face_up_nontoken_creatures_gain_the_trigger,
            "Sacrifice this creature: Until end of turn, face-up nontoken creatures you control gain \"When this creature dies, manifest the top card of your library.\"",
        ),
    ],
    delayed: &[triggered(triggers::THIS_DIES, manifest::controller_manifests, "When this creature dies, manifest the top card of your library.")],
    ..oracle::WHISPERWOOD_ELEMENTAL
};
