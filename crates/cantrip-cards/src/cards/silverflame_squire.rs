use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Untap it." (CR 611.2a, 701.26b): the pump and then the untap, on the same
/// target. Both are one resolution, so the target is pumped and untapped together.
fn pump_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 2>(g, item)?;
    effects::untap_targets(g, item)
}

/// "Target creature gets +2/+2 until end of turn. Untap it." (CR 611.2a, 701.26b) as the Adventure resolves. The Adventure is
/// then exiled (CR 716.3d).
pub static ON_ALERT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_and_untap),
    ..oracle::ON_ALERT
};

/// A 2/1 with no abilities: its characteristics come from the content JSON. It can be cast from hand, or from exile after On Alert
/// resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&ON_ALERT),
    ..oracle::SILVERFLAME_SQUIRE
};

pub static EXTRA: &[&CardDef] = &[&ON_ALERT];
