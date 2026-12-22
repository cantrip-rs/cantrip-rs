use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Tap target artifact or creature an opponent controls. If {S} was spent to cast this spell, that permanent doesn't untap during
/// its controller's next untap step" (CR 701.26a, 611.2a, 502.3, 107.4h). The snow mana is read from the record of the spell this
/// permanent became (`history::cast_of`): a creature put onto the battlefield without being cast had no mana spent, so the target
/// only taps. The permanents tapped are the ones this ability chose, so the effect is added to each of them.
fn tap_and_keep_tapped_if_snow_was_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spell = history::cast_of(g, item.object).map_or(ObjectId::NONE, |cast| cast.spell);
    let snow_spent = g.history().mana_from_spent_to_cast(spell, SourceKind::Snow) > 0;
    let permanents = targets::legal_objects(g, item);
    effects::tap_targets(g, item)?;
    if snow_spent {
        instruction(g, |g| {
            for permanent in permanents {
                g.add_effect(item.object, permanent, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tap_and_keep_tapped_if_snow_was_spent,
        "When this creature enters, tap target artifact or creature an opponent controls. If {S} was spent to cast this spell, that permanent doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::BERG_STRIDER
};
