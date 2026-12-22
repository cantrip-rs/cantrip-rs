use cantrip_api::*;
use cantrip_mechanics::{library, snow, statics, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, search your library for a snow land card, reveal it, put it into your hand, then shuffle." (CR 701.23,
/// 205.4g): one card, which may be left unfound (CR 701.23b); the card is revealed and goes to the hand (a land put into the hand is
/// not played, CR 305.4), and the library is shuffled either way.
fn search_for_a_snow_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, snow::SNOW_LAND_CARD, true)?;
    Ok(())
}

/// "This creature gets +1/+0 for each other snow permanent you control" (CR 613.4c, layer 7c, 205.4g): the snow permanents under
/// the control of this creature's controller as the earlier layers left them, not this creature itself.
fn plus_power_per_other_snow_permanent(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state.battlefield().iter().filter(|&&id| id != source && state.obj(id).controller == you && view.chars(id).supertypes.snow).count() as i32;
    chars.power = chars.power.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, search_for_a_snow_land, "When this creature enters, search your library for a snow land card, reveal it, put it into your hand, then shuffle.")],
    statics: &[static_ability(Layer::PtModify, statics::itself, plus_power_per_other_snow_permanent, "This creature gets +1/+0 for each other snow permanent you control.")],
    ..oracle::SPIRIT_OF_THE_ALDERGARD
};
