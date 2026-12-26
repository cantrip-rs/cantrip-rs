use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. If this spell was kicked, draw two cards." The destruction is of the first target
/// (CR 701.8a, 608.2b); the two cards are drawn by the spell's controller only if the kicker was paid (CR 121.1, 608.2c, 702.33a).
fn dismantling_blow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    if item.kicked > 0 {
        effects::draw(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{U}")),
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], dismantling_blow),
    ..oracle::DISMANTLING_BLOW
};
