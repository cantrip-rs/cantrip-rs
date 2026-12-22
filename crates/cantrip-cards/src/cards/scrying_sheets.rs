use cantrip_api::*;
use cantrip_mechanics::snow;
use cantrip_oracle as oracle;

/// Scrying Sheets is a snow land: "{T}: Add {C}." is its own ability (CR 305.6, 205.3i: it has no basic land type). Its look
/// ("{1}{S}, {T}") is the shared snow look-at-top helper, the same one Frost Augur uses.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}{S}, {T}"),
            snow::look_at_top_snow_card_may_take,
            "{1}{S}, {T}: Look at the top card of your library. If that card is snow, you may reveal it and put it into your hand.",
        ),
    ],
    ..oracle::SCRYING_SHEETS
};
