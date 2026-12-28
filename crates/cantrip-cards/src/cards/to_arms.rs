use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all creatures you control. Draw a card." (CR 701.26b, 608.2c): every creature its controller controls untaps, then the
/// draw. With no creature the untap does nothing and the card is still drawn.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TO_ARMS };
