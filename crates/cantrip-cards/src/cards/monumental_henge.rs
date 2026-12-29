use cantrip_api::*;
use cantrip_mechanics::{lands, library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put
/// the rest on the bottom of your library in a random order." (CR 700.6, 701.20a, 401.4).
fn look_for_a_historic_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 5, (0, 1), true, triggers::is_historic_chars, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_tapped_unless_you_control::<{ lands::sub(Subtype::Plains) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(
            cost("{2}{W}{W}, {T}"),
            look_for_a_historic_card,
            "{2}{W}{W}, {T}: Look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::MONUMENTAL_HENGE
};
