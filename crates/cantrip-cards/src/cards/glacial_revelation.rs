use cantrip_api::*;
use cantrip_mechanics::library::reveal_top_take_any_rest_to_graveyard;
use cantrip_mechanics::targets::is_permanent_card;
use cantrip_oracle as oracle;

/// "Reveal the top six cards of your library. You may put any number of snow permanent cards from among them into your hand. Put the
/// rest into your graveyard." (CR 701.20, 404.3): the cards go together, in the order their owner arranges them. With no snow
/// permanent card among the six nothing is asked.
fn reveal_six_take_snow_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    reveal_top_take_any_rest_to_graveyard(g, item.controller, item.object, 6, u32::MAX, |chars| chars.supertypes.snow && is_permanent_card(chars))
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reveal_six_take_snow_permanents), ..oracle::GLACIAL_REVELATION };
