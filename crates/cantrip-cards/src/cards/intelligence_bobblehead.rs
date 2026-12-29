use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_you_control;
use cantrip_oracle as oracle;

/// "Draw X cards, where X is the number of Bobbleheads you control." (CR 121.1, 608.2h): X is counted once, as the ability
/// resolves (the ruling), this artifact among them; "Bobblehead" is read through its words (CR 612.2).
fn draw_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = permanents_with_subtype_you_control(g, item.controller, g.words(item.object).subtype(Subtype::Bobblehead));
    g.draw(item.controller, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{5}, {T}"), draw_x, "{5}, {T}: Draw X cards, where X is the number of Bobbleheads you control."),
    ],
    ..oracle::INTELLIGENCE_BOBBLEHEAD
};
