use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Tap all creatures target player controls. Those creatures don't untap during that player's next untap step." (CR 701.26a, 611.2c,
/// 502.3): "those creatures" are all the ones that player controls as this resolves, the ones already tapped among them. It is that
/// player's untap step that counts, whoever controls the creature by then.
fn tap_all_and_keep_them_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.tap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringNextUntapStepOf(player));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], tap_all_and_keep_them_tapped), ..oracle::SLEEP };
