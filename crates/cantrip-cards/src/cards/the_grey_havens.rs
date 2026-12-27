use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The colors among the legendary creature cards in its controller's graveyard (CR 105.2), read each time the ability is offered
/// (CR 106.5). With none there is no color to choose: the ability is still offered and adds no mana.
fn colors_among_legendary_creature_cards_in_graveyard(q: &dyn Query, asker: &Asker) -> ColorSet {
    let mut colors = ColorSet::NONE;
    for id in q.state().graveyard_cards(asker.controller) {
        let c = q.chars(id);
        if c.supertypes.legendary && c.is(CardType::Creature) {
            colors = ColorSet(colors.0 | c.colors.0);
        }
    }
    colors
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::scry_one, "When The Grey Havens enters, scry 1."),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color among legendary creature cards in your graveyard.")
            .colors_from(colors_among_legendary_creature_cards_in_graveyard),
    ],
    ..oracle::THE_GREY_HAVENS
};
