use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        prevention::all_to_this_this_turn,
        "Discard a card: Prevent all damage that would be dealt to this creature this turn.",
    )],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to this creature this turn.")],
    ..oracle::TRAINED_PRONGHORN
};
