use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature has base power and toughness 4/3 until end of turn." (CR 613.4b), then "Draw a card." (CR 121.1). Nothing happens,
/// and nothing is drawn, when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::set_first_target_base_pt::<4, 3>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::ZHALFIRIN_SHAPECRAFT };
