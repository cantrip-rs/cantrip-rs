use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, {T}, Sacrifice an artifact or land: Draw a card." (CR 602.2, 118.3): the cost has the mana, the tap of Akki itself and a
/// sacrifice of an artifact or land the controller controls.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(TAP).and(sacrifice(1, targets::filters::artifact_or_land)),
        effects::draw_a_card,
        "{1}{R}, {T}, Sacrifice an artifact or land: Draw a card.",
    )],
    ..oracle::AKKI_SCRAPCHOMPER
};
