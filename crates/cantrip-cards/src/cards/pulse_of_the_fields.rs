use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain 4 life. Then if an opponent has more life than you, return Pulse of the Fields to its owner's hand." The life totals
/// are compared after the gain (CR 608.2c). The spell goes to its owner's hand from the stack, so it never reaches a graveyard.
fn gain_four_then_return_if_behind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 4);
    g.end_sentence();
    let mine = g.state().player(item.controller).life;
    if g.state().opponents(item.controller).any(|opponent| g.state().player(opponent).life > mine) {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_four_then_return_if_behind),
    ..oracle::PULSE_OF_THE_FIELDS
};
