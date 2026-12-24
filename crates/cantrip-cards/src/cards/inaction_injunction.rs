use cantrip_api::*;
use cantrip_mechanics::{detain, effects, targets};
use cantrip_oracle as oracle;

/// "Detain target creature an opponent controls. Draw a card." (CR 701.35a): the card is drawn after the detain, and not at
/// all when the target is no longer legal, since a spell with only illegal targets doesn't resolve (CR 608.2b).
fn detain_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    detain::detain_targets(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], detain_then_draw),
    ..oracle::INACTION_INJUNCTION
};
