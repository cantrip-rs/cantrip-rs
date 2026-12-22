use cantrip_api::*;
use cantrip_mechanics::vote;
use cantrip_oracle as oracle;

/// "If time gets more votes, take an extra turn after this one. If knowledge gets more votes or the vote is tied, draw three
/// cards."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        g.add_extra_turns(item.controller, 1);
    } else {
        g.draw(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["time", "knowledge"], ..oracle::PLEA_FOR_POWER };
