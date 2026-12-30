use cantrip_api::*;
use cantrip_mechanics::{attach::attach_first_target_to_second, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Aura you control" (CR 115.1, 303.4).
const AURA_YOU_CONTROL: TargetSpec = target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Aura) }>);

/// "Attach target Aura you control to target creature. Draw a card." (CR 701.3a, 303.4): the Aura moves to the creature, then the
/// controller draws. A target gone by now leaves the attachment undone, and the card is still drawn (CR 608.2b).
fn attach_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach_first_target_to_second(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[AURA_YOU_CONTROL, targets::CREATURE], attach_then_draw), ..oracle::AURA_FINESSE };
