use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "Any color that a basic land you control could produce" (CR 106.7): the colors the abilities of those lands could make, whatever
/// their costs and whether or not they are tapped. Colorless is no color (CR 106.1b); with no basic land there is no color, so the
/// ability adds nothing (CR 106.5). A nonbasic land does not count, however it could produce mana.
fn colors_your_basic_lands_could_produce(q: &dyn Query, me: &Asker) -> ColorSet {
    let mut colors = ColorSet::NONE;
    for id in q.permanents_of(me.controller) {
        if q.chars(id).is(CardType::Land) && lands::is_basic_land_card(q, id) {
            colors.0 |= q.producible_types(id).0.0;
        }
    }
    colors
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color that a basic land you control could produce.")
        .colors_from(colors_your_basic_lands_could_produce)],
    ..oracle::STAR_COMPASS
};
