use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step. Draw a card." (CR 701.26a, 611.2a, 608.2c):
/// the creature is tapped, then held tapped through its controller's next untap step, which is that player's turn's untap
/// step whoever controls it by then (the Barls Cage pattern). The draw is a separate sentence, after the creature.
fn tap_and_keep_tapped_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    g.end_sentence();
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

/// "Surge {1}{U}" (CR 702.117a): the alternative cost of an instant with surge, paid if its caster has cast another spell
/// this turn (`cantrip_mechanics::surge`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_and_keep_tapped_then_draw),
    ways: &[surge::way(mana("{1}{U}"), "Surge {1}{U}")],
    ..oracle::GRIP_OF_THE_ROIL
};
