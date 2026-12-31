use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+0 until end of turn. If this spell was kicked, that creature gains lifelink until end of turn." (CR
/// 702.33d, 611.2a): a spell that was kicked is one whose kicker cost was paid.
fn bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::target_creature_gets_and_gains_lifelink::<3, 0>(g, item)
    } else {
        effects::target_creature_gets::<3, 0>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], bite), kicker: kicker(mana("{2}{B}")), ..oracle::VAMPIRES_BITE };
