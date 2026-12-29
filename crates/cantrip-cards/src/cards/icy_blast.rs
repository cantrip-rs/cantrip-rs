use cantrip_api::*;
use cantrip_mechanics::{ferocious, targets};
use cantrip_oracle as oracle;

/// "Tap X target creatures. Ferocious - If you control a creature with power 4 or greater, those creatures don't untap during
/// their controllers' next untap steps." (CR 701.26a, 502.3, 611.2a, 608.2b): the targets still legal are tapped together, one
/// already tapped staying so; then, if the caster controls such a creature as this resolves, each is held through the next
/// untap step of whoever controls it then.
fn tap_and_perhaps_hold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.tap_together(&creatures);
    g.end_sentence();
    if ferocious::you_control(g, item.controller) {
        instruction(g, |g| {
            for creature in creatures {
                g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.counted()], tap_and_perhaps_hold), ..oracle::ICY_BLAST };
