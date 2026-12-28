use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate." (CR 701.16a)
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// Bearer of Overwhelming Truths, the back face: prowess (CR 702.108a) and "Whenever this creature deals combat damage to a
/// player, investigate." Combat damage to a creature or a planeswalker is not damage to a player and makes no Clue.
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            investigate,
            "Whenever this creature deals combat damage to a player, investigate.",
        ),
    ],
    ..oracle::BEARER_OF_OVERWHELMING_TRUTHS
};

/// Daring Sleuth, the front face: "When you sacrifice a Clue, transform this creature." (CR 701.27a) The Clue is one of yours that a
/// sacrifice moved from the battlefield (CR 701.21a); an opponent's Clue does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
        effects::transform_self,
        "When you sacrifice a Clue, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::DARING_SLEUTH
};

/// The back face investigates, so the Clue token comes with the card.
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
