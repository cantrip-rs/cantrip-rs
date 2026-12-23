use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_DRAW_YOUR_SECOND_CARD;
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "{U}, {T}: Target Merfolk can't be blocked this turn." (CR 602.2, 302.6, 115.1, 205.3m): the tap is part of the cost, so a
/// summoning-sick Daughter cannot use it; the target is a Merfolk permanent under any player's control.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_DRAW_YOUR_SECOND_CARD,
            tokens::create_a_merfolk,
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
