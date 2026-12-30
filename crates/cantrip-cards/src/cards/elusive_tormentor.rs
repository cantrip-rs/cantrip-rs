use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may pay {2}{B}. If you do, transform it." (CR 701.27a, 603.5): the optional payment is asked as the trigger
/// resolves, through the shared transform helper.
fn may_pay_to_transform_into_elusive_tormentor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_transform(g, item, mana("{2}{B}"))
}

/// Insidious Mist: "Hexproof, indestructible / This creature can't block and can't be blocked." The keywords are the
/// creature's own; the attack trigger is "Whenever this creature attacks and isn't blocked" (CR 509.1h, 603.2).
pub static BACK: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible, Keyword::CantBlock, Keyword::CantBeBlocked]),
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        may_pay_to_transform_into_elusive_tormentor,
        "Whenever this creature attacks and isn't blocked, you may pay {2}{B}. If you do, transform it.",
    )],
    ..oracle::INSIDIOUS_MIST
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(discard_cards(1)), effects::transform_self, "{1}, Discard a card: Transform this creature.")],
    back: Some(&BACK),
    ..oracle::ELUSIVE_TORMENTOR
};
