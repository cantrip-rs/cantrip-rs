use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {3}. If you control a Wizard, draw a card." (CR 118.12a, 701.6a, 121.1): the Wizard is
/// looked for after the counter, on the battlefield (this kindred spell is itself no permanent), and the card is drawn whether or
/// not {3} was paid (the ruling). With its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target_unless_pays::<3>(g, item)?;
    g.end_sentence();
    let wizard = g.words(item.object).subtype(Subtype::Wizard);
    if permanents_with_subtype_you_control(g, item.controller, wizard) > 0 {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::SAGES_DOUSING };
