use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "{2}{U}{U}, {T}: Draw a card for each Wizard you control" (CR 602.2, 121.1, 608.2h): the Wizards are counted as the ability
/// resolves, Riptide Director itself among them, being a Wizard; an opponent's do not count.
fn draw_a_card_for_each_wizard_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let wizard = lands::word(g, item.object, lands::sub(Subtype::Wizard));
    let count = permanents_with_subtype_you_control(g, item.controller, wizard);
    effects::draw(g, item, count as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}{U}").and(TAP),
        draw_a_card_for_each_wizard_you_control,
        "{2}{U}{U}, {T}: Draw a card for each Wizard you control.",
    )],
    ..oracle::RIPTIDE_DIRECTOR
};
