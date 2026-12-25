use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+1 until end of turn. If it's your turn, that creature gains trample until end of turn. Otherwise, it
/// gains first strike until end of turn." (CR 611.2a, 613.1f, 500.1): whose turn it is, is read as the second sentence resolves.
fn pump_then_trample_on_your_turn_else_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 1>(g, item)?;
    g.end_sentence();
    let keyword = if g.state().turn.active == item.controller { Keyword::Trample } else { Keyword::FirstStrike };
    effects::targets_gain(g, item, keyword)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], pump_then_trample_on_your_turn_else_first_strike),
    ..oracle::STOLEN_VITALITY
};
