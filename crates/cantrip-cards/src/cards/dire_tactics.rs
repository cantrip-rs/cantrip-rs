use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. If you don't control a Human, you lose life equal to that creature's toughness." (CR 701.13, 608.2h):
/// the Human is looked for after the exile; the toughness is the creature's as it last existed on the battlefield.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(creature);
    g.end_sentence();
    let human = g.words(item.object).subtype(Subtype::Human);
    if permanents_with_subtype_you_control(g, item.controller, human) == 0 {
        let toughness = g.chars(creature).toughness.unwrap_or(0);
        g.lose_life(item.controller, toughness);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::DIRE_TACTICS };
