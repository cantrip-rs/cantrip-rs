use cantrip_api::*;
use cantrip_mechanics::{awaken, effects, targets};
use cantrip_oracle as oracle;

/// "Tap target creature. It doesn't untap during its controller's next untap step." (CR 701.26a, 502.3), then awaken 3 (CR 702.113a).
/// The first target alone is tapped: the land is the last.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.tap(creature);
        effects::target_doesnt_untap_during_its_controllers_next_untap_step(g, item)?;
    }
    awaken::awaken(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ways: &[awaken::way(mana("{4}{U}"), "Awaken 3\u{2014}{4}{U}")],
    ..oracle::RUSH_OF_ICE
};
