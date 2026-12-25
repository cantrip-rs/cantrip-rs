use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question = Question::new("Copy", "become a copy of that card?", "Lazav keeps his name and is legendary, with hexproof and this ability", "Become a copy", "Keep current form");

/// "You may have Lazav become a copy of that card, except its name is Lazav, Dimir Mastermind, it's legendary in addition to its other
/// types, and it has hexproof and this ability" (CR 707.9a-b): the card as it is in the graveyard, or as it last was there (CR
/// 608.2h), so a Clone that died is copied as the card Clone. For good (CR 611.2a).
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let exception =
        |copied: Copiable| copied.named("Lazav, Dimir Mastermind").legendary().with_keyword(Keyword::Hexproof).with_ability(item.ability);
    copy::this_may_become_a_copy_of(g, item, card, exception, Duration::Indefinite, &BECOME_COPY).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
        may_become_a_copy,
        "Whenever a creature card is put into an opponent's graveyard from anywhere, you may have Lazav become a copy of that card, except its name is Lazav, Dimir Mastermind, it's legendary in addition to its other types, and it has hexproof and this ability.",
    )],
    ..oracle::LAZAV_DIMIR_MASTERMIND
};
