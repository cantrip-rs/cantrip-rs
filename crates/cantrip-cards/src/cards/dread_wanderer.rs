use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Activate only as a sorcery and only if you have one or fewer cards in hand." (CR 602.5): checked as the ability is
/// activated, for the card's controller.
fn you_have_one_or_fewer_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    q.state().zone(Zone::hand(asker.controller)).len() <= 1
}

/// "This creature enters tapped." (CR 614.1c): the enters hook also applies when its own ability returns it.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{2}{B}"),
        effects::return_this_card_to_battlefield,
        "{2}{B}: Return this card from your graveyard to the battlefield. Activate only as a sorcery and only if you have one or fewer cards in hand.",
    )
    .condition(you_have_one_or_fewer_cards_in_hand)
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::DREAD_WANDERER
};
