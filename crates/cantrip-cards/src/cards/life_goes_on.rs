use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "You gain 4 life. If a creature died this turn, you gain 8 life instead." (CR 119.3, 700.4): the history is read as the spell
/// resolves, so a creature that died earlier this turn, under anyone's control, counts.
fn gain_four_life_or_eight_if_a_creature_died_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = {
        let q: &dyn Query = g;
        history::creatures_died_this_turn(q, None) > 0
    };
    g.gain_life(item.controller, if died { 8 } else { 4 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_four_life_or_eight_if_a_creature_died_this_turn),
    ..oracle::LIFE_GOES_ON
};
