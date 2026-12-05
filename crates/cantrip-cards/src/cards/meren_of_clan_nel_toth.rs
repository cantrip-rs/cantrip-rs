use cantrip_api::*;
use cantrip_mechanics::triggers::{ANOTHER_CREATURE_YOU_CONTROL_DIES, YOUR_END_STEP};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "You get an experience counter" (CR 122.1): one for each creature that died, Meren leaving with them included (CR 603.10a).
fn experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_experience(item.controller, 1);
    Ok(())
}

/// "Choose target creature card in your graveyard. If that card's mana value is less than or equal to the number of
/// experience counters you have, return it to the battlefield. Otherwise, put it into your hand." Both are read as the
/// ability resolves (CR 608.2h), an {X} in the card's cost counting 0 (CR 202.3e); the comparison decides the zone, not its
/// controller. Nothing happens if the card is no longer a legal target (CR 608.2b).
fn return_by_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    if g.mana_value(card) <= g.state().player(you).experience() {
        g.put_onto_battlefield(card, you, false)?;
    } else {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ANOTHER_CREATURE_YOU_CONTROL_DIES, experience, "Whenever another creature you control dies, you get an experience counter."),
        triggered(
            YOUR_END_STEP,
            return_by_experience,
            "At the beginning of your end step, choose target creature card in your graveyard. If that card's mana value is less than or equal to the number of experience counters you have, return it to the battlefield. Otherwise, put it into your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::MEREN_OF_CLAN_NEL_TOTH
};
