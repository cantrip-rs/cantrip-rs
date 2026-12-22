use cantrip_api::*;
use cantrip_mechanics::{escape, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step." (CR 701.26a, 611.2a, 502.3): two sentences,
/// so two instructions (CR 608.2c). "Its controller" is whoever controls it as that untap step comes, and a creature already
/// tapped is held all the same.
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], tap_and_keep_tapped),
    // "Escape—{2}{U}, Exile three other cards from your graveyard." (CR 702.138a): the card itself is not one of the three.
    ways: &[escape::way(mana("{2}{U}"), 3, "Escape—{2}{U}, Exile three other cards from your graveyard")],
    ..oracle::SLEEP_OF_THE_DEAD
};
