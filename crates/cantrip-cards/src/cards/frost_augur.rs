use cantrip_api::*;
use cantrip_mechanics::snow;
use cantrip_oracle as oracle;

/// "{S}, {T}: Look at the top card of your library. If it's a snow card, you may reveal it and put it into your hand." The {S}
/// is paid by one mana from a snow source. The look is shared with Scrying Sheets (`snow::look_at_top_snow_card_may_take`).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{S}, {T}"),
        snow::look_at_top_snow_card_may_take,
        "{S}, {T}: Look at the top card of your library. If it's a snow card, you may reveal it and put it into your hand.",
    )],
    ..oracle::FROST_AUGUR
};
