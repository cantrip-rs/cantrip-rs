use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_DRAW_YOUR_SECOND_CARD;
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, create a 1/1 blue Merfolk creature token." (CR 603.2, 121.1, 111.1): the
/// trigger is `YOU_DRAW_YOUR_SECOND_CARD` (the controller's second draw of the turn); one token from the Daughter's controller.
fn merfolk_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MERFOLK, 1)?;
    Ok(())
}

/// "{U}, {T}: Target Merfolk can't be blocked this turn." (CR 602.2, 302.6, 115.1, 205.3m): the tap is part of the cost, so a
/// summoning-sick Daughter cannot use it; the target is a Merfolk permanent under any player's control.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_DRAW_YOUR_SECOND_CARD,
            merfolk_token,
            "Whenever you draw your second card each turn, create a 1/1 blue Merfolk creature token.",
        ),
        ability(
            cost("{U}").and(TAP),
            effects::target_creature_cant_be_blocked_this_turn,
            "{U}, {T}: Target Merfolk can't be blocked this turn.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Merfolk) }>)]),
    ],
    ..oracle::DAUGHTER_OF_THE_DEEP
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK];
