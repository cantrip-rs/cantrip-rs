use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You may activate loyalty abilities of Teferi on any player's turn any time you could cast an instant." (CR 606.3): the usual
/// one loyalty activation each turn still applies.
fn instant_loyalty(q: &dyn Query, asker: &Asker, source: ObjectId, index: u8, activator: PlayerId) -> bool {
    source == asker.source
        && activator == asker.controller
        && q.chars(source).abilities().nth(index as usize).and_then(|a| q.activated_ability(a)).is_some_and(|d| d.is_loyalty_ability())
}

/// "Take two extra turns after this one." (CR 500.7)
fn two_extra_turns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::loot, "+1: Draw a card, then discard a card."),
        ability(loyalty(-3), effects::target_creature_phases_out, "\u{2212}3: Target creature you don't control phases out.")
            .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
        ability(loyalty(-10), two_extra_turns, "\u{2212}10: Take two extra turns after this one."),
    ],
    instant_activation: &[instant_loyalty],
    ..oracle::TEFERI_MASTER_OF_TIME
};
