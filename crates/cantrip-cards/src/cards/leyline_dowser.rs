use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, untapped_legendary_creature_you_control};
use cantrip_oracle as oracle;

/// "Mill a card. You may put an instant or sorcery card milled this way into your hand." (CR 701.17a, 701.17d): one card at most,
/// even when a replacement effect made the mill bigger.
fn mill_a_card_may_take_an_instant_or_sorcery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_select_to_hand(g, item, 1, select::instant_or_sorcery_cards(select::up_to(1)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP),
            mill_a_card_may_take_an_instant_or_sorcery,
            "{1}, {T}: Mill a card. You may put an instant or sorcery card milled this way into your hand.",
        ),
        ability(
            Cost::tap_untapped(1, untapped_legendary_creature_you_control),
            effects::untap_self,
            "Tap an untapped legendary creature you control: Untap this artifact.",
        ),
    ],
    ..oracle::LEYLINE_DOWSER
};
