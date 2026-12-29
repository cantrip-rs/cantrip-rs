use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Any color that a land you control could produce" (CR 106.7): the colors the abilities of those lands could make now, whatever
/// their costs and whether or not they are tapped. Colorless is no color (CR 106.1b); with no color the ability adds nothing (CR 106.5).
fn colors_your_lands_could_produce(q: &dyn Query, me: &Asker) -> ColorSet {
    let mut colors = ColorSet::NONE;
    for id in q.permanents_of(me.controller) {
        if q.chars(id).is(CardType::Land) {
            colors.0 |= q.producible_types(id).0.0;
        }
    }
    colors
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color that a land you control could produce.").colors_from(colors_your_lands_could_produce)],
    ..oracle::HARVESTER_DRUID
};
