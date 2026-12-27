use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains protection from artifacts until end of turn. Draw a card." (CR 608.2c, 702.16a): the protection first,
/// then the draw, in the order the text is written.
fn protection_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gains_protection_from_type::<{ CardType::Artifact as u8 }>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], protection_and_draw),
    ..oracle::TEL_JILAD_DEFIANCE
};
